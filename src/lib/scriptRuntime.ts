// Sandboxed direct-code behaviour worker (stage 19).
// Both the editor preview and the exported HTML5 shell speak this protocol:
// main drains Rust trigger events, posts a frame, and applies returned typed
// BehaviourAction objects through the Rust engine. Zero work when no script
// exists (the host is only created when a baked behaviour carries code).

export interface ScriptLog {
  level: 'log' | 'info' | 'warn' | 'error';
  message: string;
  behaviour: number;
  behaviourName: string;
  tick: number;
}

export interface ScriptError {
  code: 'compile' | 'runtime' | 'timeout' | 'worker';
  message: string;
  behaviour?: number;
  behaviourName?: string;
  line?: number;
  column?: number;
}

export interface ScriptHostInit {
  apiVersion: number;
  /// Dev previews keep `//# sourceURL=` line maps for friendly errors; the
  /// exported shell omits them (line numbers still map via the line-preserving
  /// TypeScript stripper and the anonymous-stack fallback).
  dev?: boolean;
  scripts: Array<{ id: number; owner: number | null; name: string; code: string }>;
  variables: string;
  entities: Array<{ id: number; name: string }>;
  scenes: Array<{ id: number; name: string }>;
}

export const SCRIPT_CPU_BUDGET_MS = 50;

export const WORKER_SOURCE = String.raw`
(function () {
  'use strict';
  var blocked = ['fetch', 'XMLHttpRequest', 'WebSocket', 'EventSource', 'importScripts', 'indexedDB', 'caches', 'WebTransport', 'BroadcastChannel'];
  for (var bi = 0; bi < blocked.length; bi += 1) {
    try { self[blocked[bi]] = undefined; } catch (e) {}
  }
  var state = {
    apiVersion: 1,
    scripts: [],
    byId: {},
    vars: {},
    varById: {},
    entities: [],
    scenes: [],
    tick: 0,
    currentActions: [],
    logs: [],
    dev: false
  };
  function formatArgs(args) {
    var parts = [];
    for (var i = 0; i < args.length; i += 1) {
      var a = args[i];
      if (typeof a === 'string') parts.push(a);
      else {
        try { parts.push(JSON.stringify(a)); } catch (e) { parts.push(String(a)); }
      }
    }
    return parts.join(' ');
  }
  function pushLog(level, args, script, tick) {
    state.logs.push({
      level: level,
      message: formatArgs(args).slice(0, 500),
      behaviour: script ? script.id : 0,
      behaviourName: script ? script.name : '',
      tick: tick
    });
    if (state.logs.length > 200) state.logs.shift();
  }
  function drainLogs() {
    var out = state.logs.slice();
    state.logs.length = 0;
    return out;
  }
  function applyVariables(list) {
    var next = {};
    var nextById = {};
    for (var i = 0; i < (list || []).length; i += 1) {
      var v = list[i];
      var value = v.value;
      if (v.type === 'bool') value = Boolean(v.value);
      else if (v.type === 'text') value = v.text;
      else if (v.type !== 'number') value = Number(v.value) || 0;
      var entry = { id: v.id, name: v.name, type: v.type, value: value, text: v.text };
      next[v.name] = entry;
      nextById[String(v.id)] = v.name;
    }
    state.vars = next;
    state.varById = nextById;
  }
  function findScene(nameOrId) {
    var wanted = String(nameOrId).toLowerCase();
    for (var i = 0; i < state.scenes.length; i += 1) {
      var s = state.scenes[i];
      if (String(s.id) === wanted || String(s.name).toLowerCase() === wanted) return s;
    }
    return null;
  }
  function findEntity(nameOrId) {
    var wanted = String(nameOrId).toLowerCase();
    for (var i = 0; i < state.entities.length; i += 1) {
      var e = state.entities[i];
      if (String(e.id) === wanted || String(e.name).toLowerCase() === wanted) return e;
    }
    return null;
  }
  function lineFromError(err, script) {
    var stack = '';
    try { stack = String(err && err.stack ? err.stack : ''); } catch (e) {}
    var rest = '';
    var marker = 'pixia-script-' + script.id + '.js:';
    var idx = stack.indexOf(marker);
    if (idx >= 0) rest = stack.slice(idx + marker.length);
    else {
      var anon = stack.indexOf('<anonymous>:');
      if (anon >= 0) rest = stack.slice(anon + '<anonymous>:'.length);
    }
    if (!rest) return { line: 1, column: 1 };
    var cut = rest.split(')')[0];
    var parts = cut.split(':');
    var line = parseInt(parts[0], 10) || 1;
    var column = parseInt(parts[1], 10) || 1;
    if (line > 2) line -= 2;
    else line = 1;
    return { line: line, column: column };
  }
  function wrapError(script, err) {
    var where = lineFromError(err, script);
    return {
      code: 'runtime',
      message: String(err && err.message ? err.message : err),
      behaviour: script.id,
      behaviourName: script.name,
      line: where.line,
      column: where.column
    };
  }
  function makeGame(script) {
    function act(action) {
      state.currentActions.push({ behaviour: script.id, action: action });
    }
    function varEntry(name) {
      var entry = state.vars[String(name)];
      if (!entry) throw new Error('unknown variable: ' + name);
      return entry;
    }
    function numVar(name) {
      var entry = varEntry(name);
      if (entry.type !== 'number') throw new Error('variable "' + name + '" is not a number');
      return entry;
    }
    function changeVar(name, op, value, valueMax) {
      var entry = numVar(name);
      var v = Number(value);
      if (!isFinite(v)) throw new Error('variable value must be a finite number');
      var action = { type: 'changeVariable', variable: entry.id, op: op, value: v };
      if (valueMax !== undefined) action.valueMax = Number(valueMax);
      act(action);
      if (op === 'set') entry.value = v;
      else if (op === 'add') entry.value = Number(entry.value) + v;
      else if (op === 'sub') entry.value = Number(entry.value) - v;
      else if (op === 'mul') entry.value = Number(entry.value) * v;
      else if (op === 'div') { if (Math.abs(v) < 1e-9) throw new Error('division by zero'); entry.value = Number(entry.value) / v; }
    }
    function on(trigger, a, b) {
      var fn = typeof a === 'function' ? a : b;
      if (typeof fn !== 'function') throw new Error('game.on needs a handler function');
      var h = script.handlers;
      if (trigger === 'start' || trigger === 'update' || trigger === 'collect' || trigger === 'healthZero') h[trigger].push(fn);
      else if (trigger === 'key' || trigger === 'keyPressed') h.key.push({ key: String(a), fn: fn });
      else if (trigger === 'collide') h.collide.push({ key: String(a), fn: fn });
      else if (trigger === 'enter' || trigger === 'triggerEnter') h.enter.push({ key: String(a), fn: fn });
      else if (trigger === 'exit' || trigger === 'triggerExit') h.exit.push({ key: String(a), fn: fn });
      else if (trigger === 'event') h.event.push({ key: String(a), fn: fn });
      else if (trigger === 'variable') h.variable.push({ key: String(a), fn: fn });
      else if (trigger === 'timer') {
        var secs = Number(a);
        if (!isFinite(secs) || secs <= 0) throw new Error('timer seconds must be > 0');
        var ticks = Math.max(1, Math.round(secs * 60));
        script.timers.push({ ticks: ticks, next: state.tick + ticks, fn: fn });
      } else throw new Error('unknown trigger: ' + trigger);
    }
    return {
      apiVersion: state.apiVersion,
      on: on,
      variables: {
        get: function (name) { return varEntry(name).value; },
        set: function (name, value) { changeVar(name, 'set', value); },
        add: function (name, amount) { changeVar(name, 'add', amount); },
        sub: function (name, amount) { changeVar(name, 'sub', amount); },
        mul: function (name, factor) { changeVar(name, 'mul', factor); },
        div: function (name, divisor) { changeVar(name, 'div', divisor); },
        random: function (name, min, max) {
          var lo = Number(min), hi = Number(max);
          if (!isFinite(lo) || !isFinite(hi)) throw new Error('random range must be finite');
          changeVar(name, 'random', lo, hi);
        }
      },
      events: { broadcast: function (name) { act({ type: 'broadcastEvent', name: String(name) }); } },
      spawn: function (name, x, y, spread) {
        var entity = findEntity(name);
        if (!entity) throw new Error('entity not found: ' + name);
        act({ type: 'spawn', entity: entity.id, x: Number(x), y: Number(y), spread: Number(spread || 0) });
      },
      self: {
        tweenTo: function (x, y, seconds) { act({ type: 'tweenTo', x: Number(x), y: Number(y), duration: Number(seconds) }); },
        damage: function (amount) { act({ type: 'takeDamage', amount: Number(amount) }); },
        destroy: function () { act({ type: 'destroySelf' }); },
        moveWithKeys: function (speed) { act({ type: 'moveWithKeys', speed: Number(speed) }); },
        jump: function (power) { act({ type: 'jump', power: Number(power) }); },
        patrol: function (speed) { act({ type: 'patrol', speed: Number(speed) }); }
      },
      sound: {
        play: function (clip, volume) { act({ type: 'playSound', clip: String(clip), volume: volume === undefined ? 0.8 : Number(volume) }); },
        stop: function (clip) { act({ type: 'stopSound', clip: String(clip) }); },
        music: function (clip, crossfade) { act({ type: 'playMusic', clip: String(clip), crossfade: crossfade === undefined ? 0.6 : Number(crossfade) }); }
      },
      camera: {
        shake: function (strength, seconds) { act({ type: 'cameraShake', strength: Number(strength), duration: Number(seconds) }); },
        pan: function (x, y, seconds) { act({ type: 'cameraPan', x: Number(x), y: Number(y), duration: Number(seconds) }); },
        zoom: function (zoom, seconds) { act({ type: 'cameraZoom', zoom: Number(zoom), duration: Number(seconds) }); },
        follow: function (target) { act({ type: 'cameraFollow', target: String(target) }); }
      },
      reachGoal: function () { act({ type: 'reachGoal' }); },
      scene: {
        change: function (name) {
          var scene = findScene(name);
          if (!scene) throw new Error('scene not found: ' + name);
          act({ type: 'changeScene', scene: scene.id });
        }
      },
      log: function () { pushLog('log', Array.prototype.slice.call(arguments), script, state.tick); }
    };
  }
  function compileScript(spec) {
    var script = {
      id: spec.id,
      name: spec.name,
      owner: spec.owner,
      handlers: { start: [], update: [], key: [], collide: [], enter: [], exit: [], collect: [], healthZero: [], variable: [], event: [] },
      timers: [],
      error: null
    };
    var consoleObj = {
      log: function () { pushLog('log', Array.prototype.slice.call(arguments), script, state.tick); },
      info: function () { pushLog('info', Array.prototype.slice.call(arguments), script, state.tick); },
      warn: function () { pushLog('warn', Array.prototype.slice.call(arguments), script, state.tick); },
      error: function () { pushLog('error', Array.prototype.slice.call(arguments), script, state.tick); }
    };
    var game = makeGame(script);
    var source = spec.code + (state.dev ? '\n//# sourceURL=pixia-script-' + script.id + '.js' : '');
    try {
      var factory = new Function('game', 'console', source);
      factory(game, consoleObj);
    } catch (err) {
      script.error = wrapError(script, err);
      script.error.code = 'compile';
      return script;
    }
    return script;
  }
  function callHandlers(script, kind, ctx, filterKey) {
    var list = script.handlers[kind];
    for (var i = 0; i < list.length; i += 1) {
      var item = list[i];
      if (typeof item === 'function') {
        if (filterKey !== undefined) continue;
        item(ctx);
      } else if (filterKey === undefined || item.key === filterKey) {
        item.fn(ctx);
      }
    }
  }
  function handleFrame(msg) {
    state.tick = Number(msg.tick) || 0;
    applyVariables(msg.variables || []);
    state.currentActions = [];
    for (var s = 0; s < state.scripts.length; s += 1) {
      var script = state.scripts[s];
      for (var t = 0; t < script.timers.length; t += 1) {
        var timer = script.timers[t];
        if (state.tick >= timer.next) {
          timer.next += timer.ticks;
          timer.fn({ tick: state.tick, behaviour: script.name });
        }
      }
    }
    var events = msg.events || [];
    for (var i = 0; i < events.length; i += 1) {
      var ev = events[i];
      if (!ev || ev.behaviour === undefined || ev.behaviour === null) continue;
      var owner = state.byId[String(ev.behaviour)];
      if (!owner || owner.error) continue;
      var tr = ev.trigger || {};
      var ctx = {
        tick: state.tick,
        behaviour: owner.name,
        entity: ev.entity === undefined ? null : ev.entity,
        other: ev.other === undefined ? null : ev.other,
        key: tr.action || '',
        name: tr.tag || tr.name || '',
        value: undefined
      };
      if (tr.type === 'onStart') callHandlers(owner, 'start', ctx);
      else if (tr.type === 'onUpdate') callHandlers(owner, 'update', ctx);
      else if (tr.type === 'onKeyPressed') callHandlers(owner, 'key', ctx, tr.action);
      else if (tr.type === 'onCollide') callHandlers(owner, 'collide', ctx, tr.tag);
      else if (tr.type === 'onTriggerEnter') callHandlers(owner, 'enter', ctx, tr.tag);
      else if (tr.type === 'onTriggerExit') callHandlers(owner, 'exit', ctx, tr.tag);
      else if (tr.type === 'onCollect') callHandlers(owner, 'collect', ctx);
      else if (tr.type === 'onHealthZero') callHandlers(owner, 'healthZero', ctx);
      else if (tr.type === 'onEvent') callHandlers(owner, 'event', ctx, tr.name);
      else if (tr.type === 'onVariableChanged') {
        var varName = state.varById[String(tr.variable)];
        ctx.value = varName && state.vars[varName] ? state.vars[varName].value : undefined;
        callHandlers(owner, 'variable', ctx, varName);
      }
    }
    var actions = state.currentActions;
    state.currentActions = [];
    return { type: 'actions', actions: actions, tick: state.tick, logs: drainLogs() };
  }
  self.onmessage = function (ev) {
    var msg = ev.data || {};
    if (msg.type === 'init') {
      state.apiVersion = Number(msg.apiVersion) || 1;
      state.dev = Boolean(msg.dev);
      state.entities = msg.entities || [];
      state.scenes = msg.scenes || [];
      applyVariables(msg.variables || []);
      state.scripts = [];
      state.byId = {};
      var firstError = null;
      for (var i = 0; i < (msg.scripts || []).length; i += 1) {
        var compiled = compileScript(msg.scripts[i]);
        state.scripts.push(compiled);
        state.byId[String(compiled.id)] = compiled;
        if (compiled.error && !firstError) firstError = compiled.error;
      }
      if (firstError) self.postMessage({ type: 'error', error: firstError, logs: drainLogs() });
      else self.postMessage({ type: 'ready', logs: drainLogs() });
      return;
    }
    if (msg.type === 'frame') {
      var current = null;
      try {
        current = handleFrame(msg);
      } catch (err) {
        var owner = err && err.__pixiaScript ? err.__pixiaScript : null;
        var error = owner ? wrapError(owner, err.__pixiaError || err) : { code: 'worker', message: String(err && err.message ? err.message : err) };
        self.postMessage({ type: 'error', error: error, logs: drainLogs() });
        return;
      }
      self.postMessage(current);
    }
  };
  // Wrap handler exceptions with the owning script for line mapping.
  var originalCall = callHandlers;
  callHandlers = function (script, kind, ctx, filterKey) {
    try {
      originalCall(script, kind, ctx, filterKey);
    } catch (err) {
      var wrapped = new Error(String(err && err.message ? err.message : err));
      wrapped.__pixiaScript = script;
      wrapped.__pixiaError = err;
      throw wrapped;
    }
  };
})();
`;

interface WorkerReply {
  type: 'ready' | 'actions' | 'error';
  actions?: unknown[];
  tick?: number;
  logs?: ScriptLog[];
  error?: ScriptError;
}

export class ScriptHost {
  private worker: Worker | null = null;
  private ready = false;
  private inFlight = false;
  private disposed = false;
  private deadline: ReturnType<typeof setTimeout> | null = null;
  private readonly onActions: (actionsJson: string, tick: number) => void;
  private readonly onError: (error: ScriptError) => void;
  private readonly onLogs?: (logs: ScriptLog[]) => void;
  private readonly onReady?: () => void;

  constructor(
    init: ScriptHostInit,
    hooks: {
      onActions: (actionsJson: string, tick: number) => void;
      onError: (error: ScriptError) => void;
      onLogs?: (logs: ScriptLog[]) => void;
      onReady?: () => void;
    },
  ) {
    this.onActions = hooks.onActions;
    this.onError = hooks.onError;
    this.onLogs = hooks.onLogs;
    this.onReady = hooks.onReady;
    if (typeof Worker === 'undefined') {
      this.fail({ code: 'worker', message: 'Web Workers are not available in this browser' });
      return;
    }
    try {
      const blob = new Blob([WORKER_SOURCE], { type: 'text/javascript' });
      const url = URL.createObjectURL(blob);
      const worker = new Worker(url);
      URL.revokeObjectURL(url);
      this.worker = worker;
      worker.onmessage = (event: MessageEvent<WorkerReply>) => this.handleMessage(event.data);
      worker.onerror = (event: ErrorEvent) => {
        this.fail({ code: 'worker', message: event.message || 'script worker crashed' });
      };
      const payload = {
        type: 'init',
        apiVersion: init.apiVersion,
        dev: Boolean(init.dev),
        scripts: init.scripts,
        entities: init.entities,
        scenes: init.scenes,
        variables: this.parseVariables(init.variables),
      };
      worker.postMessage(payload);
    } catch (error) {
      this.fail({
        code: 'worker',
        message: error instanceof Error ? error.message : String(error),
      });
    }
  }

  private parseVariables(variablesJson: string): unknown[] {
    try {
      const parsed = JSON.parse(variablesJson) as { variables?: unknown[] };
      return Array.isArray(parsed.variables) ? parsed.variables : [];
    } catch {
      return [];
    }
  }

  canFrame(): boolean {
    return this.worker !== null && this.ready && !this.inFlight && !this.disposed;
  }

  get isReady(): boolean {
    return this.ready;
  }

  frame(eventsJson: string, variablesJson: string): void {
    if (!this.canFrame() || !this.worker) return;
    let events: unknown[];
    try {
      const parsed = JSON.parse(eventsJson) as unknown;
      events = Array.isArray(parsed) ? parsed : [];
    } catch {
      events = [];
    }
    if (events.length === 0) return;
    this.inFlight = true;
    const lastEvent = events[events.length - 1] as { tick?: number };
    const tick = typeof lastEvent?.tick === 'number' ? lastEvent.tick : 0;
    this.deadline = setTimeout(() => {
      this.fail({
        code: 'timeout',
        message: `script exceeded the ${SCRIPT_CPU_BUDGET_MS} ms per-tick CPU budget and was stopped`,
      });
    }, SCRIPT_CPU_BUDGET_MS);
    try {
      this.worker.postMessage({
        type: 'frame',
        tick,
        events,
        variables: this.parseVariables(variablesJson),
      });
    } catch (error) {
      this.fail({
        code: 'worker',
        message: error instanceof Error ? error.message : String(error),
      });
    }
  }

  private handleMessage(message: WorkerReply): void {
    if (this.disposed) return;
    if (message.logs && message.logs.length > 0) this.onLogs?.(message.logs);
    if (message.type === 'ready') {
      this.ready = true;
      this.onReady?.();
      return;
    }
    if (this.deadline !== null) {
      clearTimeout(this.deadline);
      this.deadline = null;
    }
    this.inFlight = false;
    if (message.type === 'error') {
      this.fail(message.error ?? { code: 'worker', message: 'unknown script error' });
      return;
    }
    if (message.type === 'actions') {
      const actions = Array.isArray(message.actions) ? message.actions : [];
      if (actions.length > 0) {
        this.onActions(JSON.stringify(actions), message.tick ?? 0);
      }
    }
  }

  private fail(error: ScriptError): void {
    if (this.disposed) return;
    this.disposed = true;
    this.ready = false;
    this.inFlight = false;
    if (this.deadline !== null) {
      clearTimeout(this.deadline);
      this.deadline = null;
    }
    if (this.worker) {
      this.worker.terminate();
      this.worker = null;
    }
    this.onError(error);
  }

  dispose(): void {
    this.disposed = true;
    this.ready = false;
    if (this.deadline !== null) {
      clearTimeout(this.deadline);
      this.deadline = null;
    }
    if (this.worker) {
      this.worker.terminate();
      this.worker = null;
    }
  }
}
