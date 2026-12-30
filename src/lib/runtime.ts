// Runtime shell (docs/04): boots the Rust/WASM simulation core, fixed 60 Hz
// accumulator + render interpolation, keyboard input map, and a batched
// WebGL2 atlas renderer with Canvas2D fallback. All simulation truth lives in
// pixia-runtime-wasm; this file is glue only.
import runtimeWasmUrl from './wasm/pixia_runtime.wasm.gz?url';
import { assetUrl } from './assets';
import type {
  AudioSettingsDto,
  CameraSettingsDto,
  ComponentDto,
  ProjectDto,
  RoomDto,
  SpriteDto,
  TransformDto,
} from './bridge';
import { defaultAudioBusSettings, type AudioBusSettings, type EmitterSoundState } from './gameAudio';
import { fetchGzipBytes } from './wasmLoad';
import { ScriptHost, type ScriptError, type ScriptLog } from './scriptRuntime';

export interface RuntimeScriptHooks {
  onScriptError?: (error: ScriptError) => void;
  onScriptLogs?: (logs: ScriptLog[]) => void;
  onScriptReady?: () => void;
}

export const ACTION_LEFT = 1 << 0;
export const ACTION_RIGHT = 1 << 1;
export const ACTION_UP = 1 << 2;
export const ACTION_DOWN = 1 << 3;
export const ACTION_JUMP = 1 << 4;
export const ACTION_RUN = 1 << 5;
export const ACTION_DASH = 1 << 6;
export const ALL_ACTIONS = 127;
export const RUNTIME_ABI_VERSION = 18;
export const TICK_HZ = 60;
export const FIXED_DT = 1 / TICK_HZ;

export interface AssetSizeRequest {
  id: number;
  width: number;
  height: number;
}

export interface AtlasRect {
  assetId: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AtlasLayout {
  width: number;
  height: number;
  rects: AtlasRect[];
}

export interface BakedAsset {
  id: number;
  name: string;
  path: string;
  licence: string;
  source: string;
  atlas: AtlasRect | null;
  frames: number;
}

export interface BakedTileAsset {
  tile: number;
  assetId: number;
}

export interface BakedLayer {
  id: number;
  name: string;
  kind: 'ground' | 'decoration' | 'collision' | 'foreground';
  tileSize: number;
  visible: boolean;
  opacity?: number;
  locked?: boolean;
  parallaxX?: number;
  parallaxY?: number;
  autotile?: 'none' | 'full256' | 'blob47';
  cells: Array<{ x: number; y: number; tile: number }>;
}

export interface BakedEntity {
  id: number;
  name: string;
  components: ComponentDto[];
}

export interface BakedScene {
  id: number;
  name: string;
  width: number;
  height: number;
  background: string | null;
  layers: BakedLayer[];
  entities: BakedEntity[];
  camera?: CameraSettingsDto;
  music?: number | null;
  rooms?: RoomDto[];
  ySort?: boolean;
  showMinimap?: boolean;
  runner?: boolean;
}

export interface BakedVariable {
  id: number;
  name: string;
  persistent?: boolean;
  value:
    | { type: 'number'; value: number }
    | { type: 'bool'; value: boolean }
    | { type: 'text'; value: string }
    | { type: 'list'; value: number[] };
}

export interface BakedBakedCard {
  trigger: { type: string } & Record<string, unknown>;
  action: { type: string } & Record<string, unknown>;
}

export interface BakedScript {
  language: 'js' | 'ts';
  code: string;
  apiVersion: number;
}

export interface BakedBehaviour {
  id?: number;
  name: string;
  owner: number | null;
  rules: BakedBakedCard[];
  script?: BakedScript | null;
}

export interface BakedData {
  schemaVersion: number;
  projectName: string;
  pixiaVersion: string;
  gameApiVersion?: number;
  tickHz: number;
  scenes: BakedScene[];
  assets: BakedAsset[];
  tileAssets: BakedTileAsset[];
  variables: BakedVariable[];
  behaviours: BakedBehaviour[];
  animations?: unknown[];
  stateMachines?: unknown[];
  audio?: AudioSettingsDto;
  uiScreens?: import('./bridge').UiScreenDto[];
  dialogues?: import('./bridge').DialogueDto[];
  quests?: import('./bridge').QuestDto[];
  items?: import('./bridge').ItemDefDto[];
  persistence?: import('./bridge').PersistenceSettingsDto;
  levelMap?: import('./bridge').LevelMapDto | null;
  tileProperties?: Array<{
    tile: number;
    properties: {
      solid: boolean;
      oneWay: boolean;
      slope: 'none' | 'upRight' | 'upLeft';
      hazard: boolean;
      trigger: boolean;
      ladder: boolean;
      ice: boolean;
      conveyor: number;
    };
  }>;
}

interface RuntimeWasmExports {
  memory: WebAssembly.Memory;
  pixia_abi_version: () => number;
  pixia_tick_hz: () => number;
  pixia_alloc: (len: number) => number;
  pixia_free: (ptr: number, len: number) => void;
  pixia_runtime_compile: (ptr: number, len: number) => number;
  pixia_runtime_set_input: (mask: number) => void;
  pixia_runtime_set_input_p2?: (mask: number) => void;
  pixia_runtime_step: () => number;
  pixia_runtime_tick_count: () => number;
  pixia_runtime_tick_hash: () => number;
  pixia_runtime_state_ptr: () => number;
  pixia_runtime_state_len: () => number;
  pixia_runtime_variable_count: () => number;
  pixia_runtime_variable_value: (index: number) => number;
  pixia_runtime_set_variable?: (index: number, value: number) => number;
  pixia_runtime_set_aim?: (dx: number, dy: number) => number;
  pixia_runtime_aim_at?: (worldX: number, worldY: number) => number;
  pixia_runtime_set_fire?: (active: number) => number;
  pixia_runtime_shooter_bullets?: () => number;
  pixia_runtime_shooter_wave?: () => number;
  pixia_runtime_shooter_boss_phase?: () => number;
  pixia_runtime_ai_count?: () => number;
  pixia_runtime_ai_x?: () => number;
  pixia_runtime_ai_y?: () => number;
  pixia_runtime_boss_phase?: () => number;
  pixia_runtime_particle_ptr?: () => number;
  pixia_runtime_particle_count?: () => number;
  pixia_runtime_particle_stride?: () => number;
  pixia_runtime_fx_ptr?: () => number;
  pixia_runtime_fx_count?: () => number;
  pixia_runtime_fx_stride?: () => number;
  pixia_runtime_set_quality?: (low: number) => void;
  pixia_runtime_set_flash_limiter?: (limit: number) => void;
  pixia_runtime_hit_stop_ticks?: () => number;
  pixia_runtime_goal_reached: () => number;
  pixia_runtime_sound_serial: () => number;
  pixia_runtime_player_health: () => number;
  pixia_runtime_player_max_health: () => number;
  pixia_runtime_active_scene: () => number;
  pixia_runtime_camera_x: () => number;
  pixia_runtime_camera_y: () => number;
  pixia_runtime_camera_zoom: () => number;
  pixia_runtime_camera_shake_x: () => number;
  pixia_runtime_camera_shake_y: () => number;
  pixia_runtime_last_sound_ptr: () => number;
  pixia_runtime_last_sound_len: () => number;
  pixia_runtime_last_sound_kind: () => number;
  pixia_runtime_last_sound_volume: () => number;
  pixia_runtime_last_sound_pan: () => number;
  pixia_runtime_last_sound_crossfade: () => number;
  pixia_runtime_sound_stop_serial: () => number;
  pixia_runtime_last_stop_ptr: () => number;
  pixia_runtime_last_stop_len: () => number;
  pixia_runtime_sound_emitter_count: () => number;
  pixia_runtime_sound_emitter_id: (index: number) => number;
  pixia_runtime_sound_emitter_clip_ptr: (index: number) => number;
  pixia_runtime_sound_emitter_clip_len: (index: number) => number;
  pixia_runtime_sound_emitter_volume: (index: number) => number;
  pixia_runtime_sound_emitter_pan: (index: number) => number;
  pixia_runtime_sound_emitter_loop: (index: number) => number;
  pixia_runtime_variables_json: () => number;
  pixia_runtime_variables_free: (ptr: number, len: number) => void;
  pixia_runtime_script_events: () => number;
  pixia_runtime_script_events_free: (ptr: number, len: number) => void;
  pixia_runtime_script_actions: (ptr: number, len: number) => number;
  pixia_runtime_ui_bindings: () => number;
  pixia_runtime_ui_free: (ptr: number, len: number) => void;
  pixia_runtime_ui_action: (widgetId: number) => number;
  pixia_runtime_ui_paused: () => number;
  pixia_runtime_toggle_pause: () => number;
  pixia_runtime_animation_count: () => number;
  pixia_runtime_animation_owner: (index: number) => number;
  pixia_runtime_animation_frame: (index: number) => number;
  pixia_runtime_animation_state: (index: number) => number;
  pixia_runtime_anim_event_serial: () => number;
  pixia_runtime_last_anim_event_ptr: () => number;
  pixia_runtime_last_anim_event_len: () => number;
  pixia_runtime_story_json: () => number;
  pixia_runtime_story_free: (ptr: number, len: number) => void;
  pixia_runtime_story_save_json: () => number;
  pixia_runtime_story_load_json: (ptr: number, len: number) => number;
  pixia_runtime_interact: () => number;
  pixia_runtime_dialogue_advance: () => number;
  pixia_runtime_dialogue_choose: (choiceIndex: number) => number;
  pixia_runtime_dialogue_close: () => number;
  pixia_runtime_item_use: (index: number) => number;
  pixia_runtime_item_equip: (index: number) => number;
  pixia_runtime_checkpoint_serial: () => number;
  pixia_runtime_start_scene: (sceneId: number) => number;
  pixia_runtime_persistent_vars_json: () => number;
  pixia_runtime_persistent_vars_load: (ptr: number, len: number) => number;
  pixia_runtime_save_export: (ptr: number, len: number) => number;
  pixia_runtime_save_import: (ptr: number, len: number) => number;
}

interface RuntimeCompileResponse {
  ok: boolean;
  dataJson?: string;
  atlas?: AtlasLayout;
  tickHz?: number;
  error?: { code: string; message: string };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function parseCompileResponse(value: unknown): RuntimeCompileResponse {
  if (!isRecord(value) || typeof value.ok !== 'boolean') {
    throw new Error('Runtime core returned a malformed compile response');
  }
  if (!value.ok) {
    const error = isRecord(value.error)
      ? `${String(value.error.code)}: ${String(value.error.message)}`
      : 'compile failed';
    throw new Error(error);
  }
  if (typeof value.dataJson !== 'string') {
    throw new Error('Runtime core returned no baked data');
  }
  return value as unknown as RuntimeCompileResponse;
}

function parseBakedData(json: string): BakedData {
  const value: unknown = JSON.parse(json);
  if (
    !isRecord(value) ||
    !Array.isArray(value.scenes) ||
    !Array.isArray(value.assets) ||
    !Array.isArray(value.tileAssets)
  ) {
    throw new Error('Baked runtime data is malformed');
  }
  return value as unknown as BakedData;
}

let runtimeWasmPromise: Promise<RuntimeWasmExports> | null = null;

async function loadRuntimeWasm(): Promise<RuntimeWasmExports> {
  if (!runtimeWasmPromise) {
    runtimeWasmPromise = (async () => {
      const bytes = await fetchGzipBytes(runtimeWasmUrl, 'Runtime WASM');
      const { instance } = await WebAssembly.instantiate(bytes, {});
      const exports = instance.exports as unknown as RuntimeWasmExports;
      if (exports.pixia_abi_version() !== RUNTIME_ABI_VERSION) {
        throw new Error('Runtime WASM ABI version mismatch');
      }
      return exports;
    })().catch((error: unknown) => {
      runtimeWasmPromise = null;
      throw error;
    });
  }
  return runtimeWasmPromise;
}

export interface RuntimeEngine {
  data: BakedData;
  atlas: AtlasLayout;
  tickHz: number;
  stateFloats(): Float32Array;
  setInput(mask: number): void;
  setInputP2(mask: number): void;
  setAim(dx: number, dy: number): number;
  aimAt(worldX: number, worldY: number): number;
  setFire(active: number): number;
  shooterBullets(): number;
  shooterWave(): number;
  shooterBossPhase(): number;
  aiCount(): number;
  aiX(): number;
  aiY(): number;
  bossPhase(): number;
  particleCount(): number;
  particleFloats(): Float32Array;
  fxCount(): number;
  fxFloats(): Float32Array;
  setQuality(low: boolean): void;
  setFlashLimiter(on: boolean): void;
  hitStopTicks(): number;
  step(): number;
  tickCount(): number;
  tickHash(): number;
  statePtr(): number;
  stateLen(): number;
  memoryBuffer(): ArrayBuffer;
  variableCount(): number;
  variableValue(index: number): number;
  setVariable(index: number, value: number): number;
  goalReached(): boolean;
  soundSerial(): number;
  playerHealth(): number;
  playerMaxHealth(): number;
  activeScene(): number;
  cameraX(): number;
  cameraY(): number;
  cameraZoom(): number;
  cameraShakeX(): number;
  cameraShakeY(): number;
  lastSound(): string;
  lastSoundKind(): number;
  lastSoundVolume(): number;
  lastSoundPan(): number;
  lastSoundCrossfade(): number;
  soundStopSerial(): number;
  lastStop(): string;
  soundEmitterCount(): number;
  soundEmitterId(index: number): number;
  soundEmitterClip(index: number): string;
  soundEmitterVolume(index: number): number;
  soundEmitterPan(index: number): number;
  soundEmitterLoop(index: number): boolean;
  variablesJson(): string;
  scriptEvents(): string;
  scriptActions(actionsJson: string): number;
  uiBindings(): string;
  uiAction(widgetId: number): number;
  uiPaused(): boolean;
  togglePause(): boolean;
  animationCount(): number;
  animationOwner(index: number): number;
  animationFrame(index: number): number;
  animationState(index: number): number;
  animationEventSerial(): number;
  lastAnimationEvent(): string;
  storyJson(): string;
  storySaveJson(): string;
  storyLoadJson(json: string): boolean;
  interact(): number;
  dialogueAdvance(): number;
  dialogueChoose(choiceIndex: number): number;
  dialogueClose(): number;
  itemUse(index: number): number;
  itemEquip(index: number): number;
  checkpointSerial(): number;
  startScene(sceneId: number): number;
  persistentVariablesJson(): string;
  loadPersistentVariables(json: string): number;
  exportSave(metaJson: string): string;
  importSave(json: string): number;
}

/** Compiles a project through the Rust compiler and loads the WASM sim. */
export async function compileRuntime(
  project: ProjectDto,
  sizes: AssetSizeRequest[],
  seed?: number,
): Promise<RuntimeEngine> {
  const wasm = await loadRuntimeWasm();
  const encoder = new TextEncoder();
  const request: Record<string, unknown> = { project, sizes };
  if (seed !== undefined) request.seed = seed;
  const input = encoder.encode(JSON.stringify(request));
  const inPtr = wasm.pixia_alloc(input.length);
  new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
  // The Rust export takes ownership of the input allocation.
  const outPtr = wasm.pixia_runtime_compile(inPtr, input.length);
  const view = new DataView(wasm.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const payload = new Uint8Array(wasm.memory.buffer, outPtr + 4, length);
  const text = new TextDecoder().decode(payload);
  wasm.pixia_free(outPtr, 4 + length);
  const response = parseCompileResponse(JSON.parse(text));
  const data = parseBakedData(response.dataJson ?? '');
  const atlas: AtlasLayout = response.atlas ?? { width: 1, height: 1, rects: [] };
  let cachedStatePtr = -1;
  let cachedStateLen = -1;
  let cachedStateView = new Float32Array(0);
  const stateFloats = (): Float32Array => {
    const ptr = wasm.pixia_runtime_state_ptr();
    const len = wasm.pixia_runtime_state_len();
    if (ptr === 0 || len === 0) return cachedStateView;
    if (ptr !== cachedStatePtr || len !== cachedStateLen) {
      cachedStatePtr = ptr;
      cachedStateLen = len;
      cachedStateView = new Float32Array(wasm.memory.buffer, ptr, len);
    }
    return cachedStateView;
  };
  let cachedParticlePtr = -1;
  let cachedParticleView = new Float32Array(0);
  let cachedFxPtr = -1;
  let cachedFxCount = -1;
  let cachedFxView = new Float32Array(0);
  const particleFloats = (): Float32Array => {
    const ptr = wasm.pixia_runtime_particle_ptr ? wasm.pixia_runtime_particle_ptr() : 0;
    if (ptr === 0) return cachedParticleView;
    if (ptr !== cachedParticlePtr || cachedParticleView.buffer !== wasm.memory.buffer) {
      cachedParticlePtr = ptr;
      cachedParticleView = new Float32Array(wasm.memory.buffer, ptr, 2048 * 7);
    }
    return cachedParticleView;
  };
  const fxFloats = (): Float32Array => {
    const ptr = wasm.pixia_runtime_fx_ptr ? wasm.pixia_runtime_fx_ptr() : 0;
    const count = wasm.pixia_runtime_fx_count ? wasm.pixia_runtime_fx_count() : 0;
    if (ptr === 0 || count === 0) return cachedFxView;
    if (
      ptr !== cachedFxPtr ||
      count !== cachedFxCount ||
      cachedFxView.buffer !== wasm.memory.buffer
    ) {
      cachedFxPtr = ptr;
      cachedFxCount = count;
      cachedFxView = new Float32Array(wasm.memory.buffer, ptr, count * 5);
    }
    return cachedFxView;
  };
  return {
    data,
    atlas,
    tickHz: response.tickHz ?? TICK_HZ,
    statePtr: () => wasm.pixia_runtime_state_ptr(),
    stateLen: () => wasm.pixia_runtime_state_len(),
    stateFloats,
    memoryBuffer: () => wasm.memory.buffer,
    setInput: (mask: number) => wasm.pixia_runtime_set_input(mask & ALL_ACTIONS),
    setInputP2: (mask: number) => {
      if (wasm.pixia_runtime_set_input_p2) wasm.pixia_runtime_set_input_p2(mask & ALL_ACTIONS);
    },
    setAim: (dx: number, dy: number) =>
      wasm.pixia_runtime_set_aim ? wasm.pixia_runtime_set_aim(dx, dy) : 0,
    aimAt: (worldX: number, worldY: number) =>
      wasm.pixia_runtime_aim_at ? wasm.pixia_runtime_aim_at(worldX, worldY) : 0,
    setFire: (active: number) =>
      wasm.pixia_runtime_set_fire ? wasm.pixia_runtime_set_fire(active) : 0,
    shooterBullets: () =>
      wasm.pixia_runtime_shooter_bullets ? wasm.pixia_runtime_shooter_bullets() : 0,
    shooterWave: () => (wasm.pixia_runtime_shooter_wave ? wasm.pixia_runtime_shooter_wave() : 0),
    shooterBossPhase: () =>
      wasm.pixia_runtime_shooter_boss_phase ? wasm.pixia_runtime_shooter_boss_phase() : 0,
    aiCount: () => (wasm.pixia_runtime_ai_count ? wasm.pixia_runtime_ai_count() : 0),
    aiX: () => (wasm.pixia_runtime_ai_x ? wasm.pixia_runtime_ai_x() : 0),
    aiY: () => (wasm.pixia_runtime_ai_y ? wasm.pixia_runtime_ai_y() : 0),
    bossPhase: () => (wasm.pixia_runtime_boss_phase ? wasm.pixia_runtime_boss_phase() : 0),
    particleCount: () =>
      wasm.pixia_runtime_particle_count ? wasm.pixia_runtime_particle_count() : 0,
    particleFloats,
    fxCount: () => (wasm.pixia_runtime_fx_count ? wasm.pixia_runtime_fx_count() : 0),
    fxFloats,
    setQuality: (low: boolean) => {
      if (wasm.pixia_runtime_set_quality) wasm.pixia_runtime_set_quality(low ? 1 : 0);
    },
    setFlashLimiter: (on: boolean) => {
      if (wasm.pixia_runtime_set_flash_limiter) {
        wasm.pixia_runtime_set_flash_limiter(on ? 1 : 0);
      }
    },
    hitStopTicks: () =>
      wasm.pixia_runtime_hit_stop_ticks ? wasm.pixia_runtime_hit_stop_ticks() : 0,
    step: () => wasm.pixia_runtime_step(),
    tickCount: () => wasm.pixia_runtime_tick_count(),
    tickHash: () => wasm.pixia_runtime_tick_hash(),
    variableCount: () => wasm.pixia_runtime_variable_count(),
    variableValue: (index: number) => wasm.pixia_runtime_variable_value(index),
    setVariable: (index: number, value: number) =>
      wasm.pixia_runtime_set_variable ? wasm.pixia_runtime_set_variable(index, value) : 0,
    goalReached: () => wasm.pixia_runtime_goal_reached() !== 0,
    soundSerial: () => wasm.pixia_runtime_sound_serial(),
    playerHealth: () => wasm.pixia_runtime_player_health(),
    playerMaxHealth: () => wasm.pixia_runtime_player_max_health(),
    activeScene: () => wasm.pixia_runtime_active_scene(),
    cameraX: () => wasm.pixia_runtime_camera_x(),
    cameraY: () => wasm.pixia_runtime_camera_y(),
    cameraZoom: () => wasm.pixia_runtime_camera_zoom(),
    cameraShakeX: () => wasm.pixia_runtime_camera_shake_x(),
    cameraShakeY: () => wasm.pixia_runtime_camera_shake_y(),
    lastSound: () => {
      const ptr = wasm.pixia_runtime_last_sound_ptr();
      const len = wasm.pixia_runtime_last_sound_len();
      if (ptr === 0 || len === 0) return '';
      const bytes = new Uint8Array(wasm.memory.buffer, ptr, len);
      return new TextDecoder().decode(bytes);
    },
    lastSoundKind: () => wasm.pixia_runtime_last_sound_kind(),
    lastSoundVolume: () => wasm.pixia_runtime_last_sound_volume(),
    lastSoundPan: () => wasm.pixia_runtime_last_sound_pan(),
    lastSoundCrossfade: () => wasm.pixia_runtime_last_sound_crossfade(),
    soundStopSerial: () => wasm.pixia_runtime_sound_stop_serial(),
    lastStop: () => {
      const ptr = wasm.pixia_runtime_last_stop_ptr();
      const len = wasm.pixia_runtime_last_stop_len();
      if (ptr === 0 || len === 0) return '';
      return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr, len));
    },
    soundEmitterCount: () => wasm.pixia_runtime_sound_emitter_count(),
    soundEmitterId: (index: number) => wasm.pixia_runtime_sound_emitter_id(index),
    soundEmitterClip: (index: number) => {
      const ptr = wasm.pixia_runtime_sound_emitter_clip_ptr(index);
      const len = wasm.pixia_runtime_sound_emitter_clip_len(index);
      if (ptr === 0 || len === 0) return '';
      return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr, len));
    },
    soundEmitterVolume: (index: number) => wasm.pixia_runtime_sound_emitter_volume(index),
    soundEmitterPan: (index: number) => wasm.pixia_runtime_sound_emitter_pan(index),
    soundEmitterLoop: (index: number) => wasm.pixia_runtime_sound_emitter_loop(index) !== 0,
    variablesJson: () => {
      const ptr = wasm.pixia_runtime_variables_json();
      if (ptr === 0) return '{\"variables\":[]}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_variables_free(ptr, 4 + len);
      return text;
    },
    scriptEvents: () => {
      const ptr = wasm.pixia_runtime_script_events();
      if (ptr === 0) return '[]';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_script_events_free(ptr, 4 + len);
      return text;
    },
    scriptActions: (actionsJson: string) => {
      const encoded = encoder.encode(actionsJson);
      const ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      return wasm.pixia_runtime_script_actions(ptr, encoded.length);
    },
    uiBindings: () => {
      const ptr = wasm.pixia_runtime_ui_bindings();
      if (ptr === 0) return '{}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_ui_free(ptr, 4 + len);
      return text;
    },
    uiAction: (widgetId: number) => wasm.pixia_runtime_ui_action(widgetId),
    uiPaused: () => wasm.pixia_runtime_ui_paused() !== 0,
    togglePause: () => wasm.pixia_runtime_toggle_pause() !== 0,
    animationCount: () => wasm.pixia_runtime_animation_count(),
    animationOwner: (index: number) => wasm.pixia_runtime_animation_owner(index),
    animationFrame: (index: number) => wasm.pixia_runtime_animation_frame(index),
    animationState: (index: number) => wasm.pixia_runtime_animation_state(index),
    animationEventSerial: () => wasm.pixia_runtime_anim_event_serial(),
    lastAnimationEvent: () => {
      const ptr = wasm.pixia_runtime_last_anim_event_ptr();
      const len = wasm.pixia_runtime_last_anim_event_len();
      if (ptr === 0 || len === 0) return '';
      const bytes = new Uint8Array(wasm.memory.buffer, ptr, len);
      return new TextDecoder().decode(bytes);
    },
    storyJson: () => {
      const ptr = wasm.pixia_runtime_story_json();
      if (ptr === 0) return '{"dialogue":null,"prompt":null,"quests":[],"inventory":[]}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_story_free(ptr, 4 + len);
      return text;
    },
    storySaveJson: () => {
      const ptr = wasm.pixia_runtime_story_save_json();
      if (ptr === 0) return '{}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_story_free(ptr, 4 + len);
      return text;
    },
    storyLoadJson: (json: string) => {
      const encoded = encoder.encode(json);
      const ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      return wasm.pixia_runtime_story_load_json(ptr, encoded.length) !== 0;
    },
    interact: () => wasm.pixia_runtime_interact(),
    dialogueAdvance: () => wasm.pixia_runtime_dialogue_advance(),
    dialogueChoose: (choiceIndex: number) => wasm.pixia_runtime_dialogue_choose(choiceIndex),
    dialogueClose: () => wasm.pixia_runtime_dialogue_close(),
    itemUse: (index: number) => wasm.pixia_runtime_item_use(index),
    itemEquip: (index: number) => wasm.pixia_runtime_item_equip(index),
    checkpointSerial: () => wasm.pixia_runtime_checkpoint_serial(),
    startScene: (sceneId: number) => wasm.pixia_runtime_start_scene(sceneId),
    persistentVariablesJson: () => {
      const ptr = wasm.pixia_runtime_persistent_vars_json();
      if (ptr === 0) return '{"variables":[]}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_story_free(ptr, 4 + len);
      return text;
    },
    loadPersistentVariables: (json: string) => {
      const encoded = encoder.encode(json);
      const ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      return wasm.pixia_runtime_persistent_vars_load(ptr, encoded.length);
    },
    exportSave: (metaJson: string) => {
      const encoded = encoder.encode(metaJson);
      const ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      const outPtr = wasm.pixia_runtime_save_export(ptr, encoded.length);
      if (outPtr === 0) return '{}';
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(outPtr, true);
      const bytes = new Uint8Array(wasm.memory.buffer, outPtr + 4, len);
      const text = new TextDecoder().decode(bytes);
      wasm.pixia_runtime_story_free(outPtr, 4 + len);
      return text;
    },
    importSave: (json: string) => {
      const encoded = encoder.encode(json);
      const ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      return wasm.pixia_runtime_save_import(ptr, encoded.length);
    },
  };
}

export interface RuntimeAtlas {
  canvas: HTMLCanvasElement;
  width: number;
  height: number;
}

/** Packs loaded project images into one atlas canvas using Rust's layout. */
export function buildAtlasCanvas(
  data: BakedData,
  atlas: AtlasLayout,
  imagesByUrl: ReadonlyMap<string, HTMLImageElement>,
): RuntimeAtlas {
  const width = Math.max(1, Math.round(atlas.width));
  const height = Math.max(1, Math.round(atlas.height));
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  if (!ctx) return { canvas, width, height };
  ctx.imageSmoothingEnabled = false;
  for (const asset of data.assets) {
    const rect = asset.atlas;
    if (!rect) continue;
    const url = assetUrl(asset.path);
    const image = url ? imagesByUrl.get(url) : undefined;
    if (!image) continue;
    ctx.drawImage(image, rect.x, rect.y, rect.width, rect.height);
  }
  return { canvas, width, height };
}

export function runtimeControlMask(codes: ReadonlySet<string>): number {
  let mask = 0;
  if (codes.has('ArrowLeft') || codes.has('KeyA')) mask |= ACTION_LEFT;
  if (codes.has('ArrowRight') || codes.has('KeyD')) mask |= ACTION_RIGHT;
  if (codes.has('ArrowUp') || codes.has('KeyW')) mask |= ACTION_UP;
  if (codes.has('ArrowDown') || codes.has('KeyS')) mask |= ACTION_DOWN;
  if (codes.has('Space') || codes.has('KeyZ') || codes.has('ArrowUp') || codes.has('KeyW')) {
    mask |= ACTION_JUMP;
  }
  if (codes.has('ShiftLeft') || codes.has('ShiftRight')) mask |= ACTION_RUN;
  if (codes.has('KeyX') || codes.has('KeyC')) mask |= ACTION_DASH;
  if (codes.has('PadLeft')) mask |= ACTION_LEFT;
  if (codes.has('PadRight')) mask |= ACTION_RIGHT;
  if (codes.has('PadUp')) mask |= ACTION_UP;
  if (codes.has('PadDown')) mask |= ACTION_DOWN;
  if (codes.has('PadJump')) mask |= ACTION_JUMP;
  if (codes.has('PadDash')) mask |= ACTION_DASH;
  if (codes.has('PadRun')) mask |= ACTION_RUN;
  return mask;
}

const GAME_CODES = new Set([
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
  'KeyA',
  'KeyD',
  'KeyW',
  'KeyS',
  'KeyZ',
  'Space',
  'ShiftLeft',
  'ShiftRight',
  'KeyX',
  'KeyC',
]);

export interface RuntimeStats {
  fps: number;
  frameMs: number;
  tickMs: number;
  drawCalls: number;
  tickCount: number;
  tickHash: number;
  entityCount: number;
  playerX: number;
  playerY: number;
  renderer: 'webgl2' | 'canvas2d';
  variables: number[];
  goalReached: boolean;
  soundSerial: number;
  lastSound: string;
  playerHealth: number;
  playerMaxHealth: number;
  activeScene: number;
  cameraX: number;
  cameraY: number;
  cameraZoom: number;
  cameraShake: number;
  shooterBullets: number;
  shooterWave: number;
  shooterBossPhase: number;
  aiCount: number;
  aiX: number;
  aiY: number;
  bossPhase: number;
  particleCount: number;
  hitStop: number;
  checkpointSerial: number;
}

interface EntityVisual {
  stateIndex: number;
  entityId: number;
  rect: AtlasRect;
  x: number;
  y: number;
  opacity: number;
  rotation: number;
  scaleX: number;
  scaleY: number;
  tint: readonly [number, number, number];
  order: number;
  layer: number;
  frames: number;
  isPlayer: boolean;
  isEnemy: boolean;
}

interface TileVisual {
  x: number;
  y: number;
  size: number;
  rect: AtlasRect;
  opacity: number;
  parallaxX: number;
  foreground: boolean;
}

function hexToRgb(value: string): [number, number, number] {
  if (value.length === 7 && value.startsWith('#')) {
    const r = Number.parseInt(value.slice(1, 3), 16);
    const g = Number.parseInt(value.slice(3, 5), 16);
    const b = Number.parseInt(value.slice(5, 7), 16);
    if (Number.isFinite(r) && Number.isFinite(g) && Number.isFinite(b)) {
      return [r / 255, g / 255, b / 255];
    }
  }
  return [1, 1, 1];
}

const VERTEX_FLOATS = 8;
const MAX_VERTICES = 16384;
// Two triangles in (u, v) corner order: TL, TR, BL, TR, BR, BL.
const QUAD_ORDER: readonly (readonly [number, number])[] = [
  [0, 0],
  [1, 0],
  [0, 1],
  [1, 0],
  [1, 1],
  [0, 1],
];

export class RuntimeRenderer {
  readonly kind: 'webgl2' | 'canvas2d';
  private readonly canvas: HTMLCanvasElement;
  private readonly gl: WebGL2RenderingContext | null = null;
  private readonly ctx2d: CanvasRenderingContext2D | null = null;
  private readonly atlas: RuntimeAtlas;
  private sceneWidth = 960;
  private sceneHeight = 540;
  private tiles: TileVisual[] = [];
  private entities: EntityVisual[] = [];
  private ySort = false;
  private runnerMode = false;
  private lastPlayerVx = 0;
  private animationFrames = new Map<number, number>();

  setAnimationFrames(frames: Map<number, number>): void {
    this.animationFrames.clear();
    for (const [owner, frame] of frames) this.animationFrames.set(owner, frame);
  }

  setCamera(camera: {
    x: number;
    y: number;
    zoom: number;
    shakeX: number;
    shakeY: number;
  }): void {
    this.cameraX = camera.x;
    this.cameraY = camera.y;
    this.cameraZoom = Math.max(0.25, Math.min(4, camera.zoom || 1));
    this.cameraShakeX = camera.shakeX;
    this.cameraShakeY = camera.shakeY;
  }
  private readonly vertexData = new Float32Array(MAX_VERTICES * VERTEX_FLOATS);
  private readonly tileMap = new Map<number, AtlasRect>();
  private backgroundRect: AtlasRect | null = null;
  private sceneBackground: readonly [number, number, number] = [12 / 255, 14 / 255, 20 / 255];
  private playerStateIndex: number | null = null;
  private cameraX = 0;
  private cameraY = 0;
  private cameraZoom = 1;
  private cameraShakeX = 0;
  private cameraShakeY = 0;
  private engineParticles: Float32Array = new Float32Array(0);
  private engineParticleCount = 0;
  private engineFx: Float32Array = new Float32Array(0);
  private lastPlayerVy = 0;
  private readonly particles = Array.from({ length: 64 }, () => ({
    active: false,
    x: 0,
    y: 0,
    vx: 0,
    vy: 0,
    born: 0,
    life: 24,
    color: [1, 1, 1] as [number, number, number],
    size: 4,
  }));
  private nextParticle = 0;
  private program: WebGLProgram | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private vbo: WebGLBuffer | null = null;
  private texture: WebGLTexture | null = null;
  private cssWidth = 1;
  private cssHeight = 1;
  private deviceWidth = 1;
  private deviceHeight = 1;
  private destroyed = false;
  lastDrawCalls = 0;

  constructor(
    canvas: HTMLCanvasElement,
    data: BakedData,
    atlas: RuntimeAtlas,
    forceCanvas2d: boolean,
  ) {
    this.canvas = canvas;
    this.atlas = atlas;
    this.setScene(data, 0);

    if (!forceCanvas2d) {
      const gl = canvas.getContext('webgl2', {
        antialias: false,
        alpha: false,
        depth: false,
        stencil: false,
        powerPreference: 'low-power',
      });
      if (gl && this.initWebGL(gl)) {
        this.gl = gl;
        this.kind = 'webgl2';
        return;
      }
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('No WebGL2 or Canvas2D context available');
    this.ctx2d = ctx;
    this.kind = 'canvas2d';
  }

  setScene(data: BakedData, sceneIndex: number): void {
    const scene = data.scenes[sceneIndex] ?? data.scenes[0];
    this.sceneWidth = Math.max(1, scene?.width ?? 960);
    this.sceneHeight = Math.max(1, scene?.height ?? 540);
    this.sceneBackground = scene?.background
      ? hexToRgb(scene.background)
      : [12 / 255, 14 / 255, 20 / 255];
    this.tiles = [];
    this.entities = [];
    this.ySort = scene?.ySort ?? false;
    this.runnerMode = scene?.runner ?? false;
    this.lastPlayerVx = 0;
    this.tileMap.clear();
    this.backgroundRect = null;
    this.playerStateIndex = null;
    this.cameraX = 0;
    this.lastPlayerVy = 0;
    for (const particle of this.particles) particle.active = false;
    const rectByAsset = new Map<number, AtlasRect>();
    const framesByAsset = new Map<number, number>();
    for (const asset of data.assets) {
      if (asset.atlas) rectByAsset.set(asset.id, asset.atlas);
      framesByAsset.set(asset.id, asset.frames || 1);
      if (asset.path.endsWith('background.png') && asset.atlas) {
        this.backgroundRect = asset.atlas;
      }
    }
    for (const tileAsset of data.tileAssets) {
      const rect = rectByAsset.get(tileAsset.assetId);
      if (rect) this.tileMap.set(tileAsset.tile, rect);
    }
    if (!scene) return;
    for (const layer of scene.layers) {
      if (!layer.visible) continue;
      if (layer.kind === 'collision') continue;
      for (const cell of layer.cells) {
        if (cell.tile === 0) continue;
        const rect = this.tileMap.get(cell.tile);
        if (!rect) continue;
        this.tiles.push({
          x: cell.x * layer.tileSize,
          y: cell.y * layer.tileSize,
          size: layer.tileSize,
          rect,
          opacity: Math.min(1, Math.max(0, layer.opacity ?? 1)),
          parallaxX: layer.parallaxX ?? 1,
          foreground: layer.kind === 'foreground',
        });
      }
    }
    let stateIndex = 0;
    const visuals: EntityVisual[] = [];
    for (const entity of scene.entities) {
      const transform = entity.components.find(
        (component): component is TransformDto => component.type === 'transform',
      );
      if (!transform) continue;
      const sprite = entity.components.find(
        (component): component is SpriteDto => component.type === 'sprite',
      );
      let tags: string[] = [];
      for (const component of entity.components) {
        if (component.type === 'tag') tags = component.tags;
      }
      const rect = sprite && sprite.asset !== null ? rectByAsset.get(sprite.asset) : undefined;
      if (sprite && rect) {
        const isPlayer = tags.includes('player');
        const isEnemy = tags.includes('enemy');
        if (isPlayer && this.playerStateIndex === null) {
          this.playerStateIndex = stateIndex;
        }
        visuals.push({
          stateIndex,
          entityId: entity.id,
          rect,
          x: transform.x,
          y: transform.y,
          opacity: Math.min(1, Math.max(0, sprite.opacity)),
          rotation: transform.rotation,
          scaleX: transform.scaleX,
          scaleY: transform.scaleY,
          tint: hexToRgb(sprite.tint),
          order: sprite.sortingLayer * 1000 + sprite.orderInLayer,
          layer: sprite.sortingLayer,
          frames: (sprite.asset !== null ? framesByAsset.get(sprite.asset) : 1) ?? 1,
          isPlayer,
          isEnemy,
        });
      }
      stateIndex += 1;
    }
    visuals.sort((a, b) => a.order - b.order || a.stateIndex - b.stateIndex);
    this.entities = visuals;
  }

  private initWebGL(gl: WebGL2RenderingContext): boolean {
    const vs = `#version 300 es
      in vec2 a_position; in vec2 a_uv; in vec4 a_color;
      out vec2 v_uv; out vec4 v_color;
      void main(){ gl_Position = vec4(a_position, 0.0, 1.0); v_uv = a_uv; v_color = a_color; }`;
    const fs = `#version 300 es
      precision mediump float; uniform sampler2D u_texture;
      in vec2 v_uv; in vec4 v_color; out vec4 o;
      void main(){
        o = v_color.a < 0.0 ? vec4(v_color.rgb, -v_color.a) : texture(u_texture, v_uv) * v_color;
      }`;
    const compile = (type: number, source: string): WebGLShader | null => {
      const shader = gl.createShader(type);
      if (!shader) return null;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
        gl.deleteShader(shader);
        return null;
      }
      return shader;
    };
    const vShader = compile(gl.VERTEX_SHADER, vs);
    const fShader = compile(gl.FRAGMENT_SHADER, fs);
    if (!vShader || !fShader) return false;
    const program = gl.createProgram();
    if (!program) return false;
    gl.attachShader(program, vShader);
    gl.attachShader(program, fShader);
    gl.bindAttribLocation(program, 0, 'a_position');
    gl.bindAttribLocation(program, 1, 'a_uv');
    gl.bindAttribLocation(program, 2, 'a_color');
    gl.linkProgram(program);
    gl.deleteShader(vShader);
    gl.deleteShader(fShader);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      gl.deleteProgram(program);
      return false;
    }
    const vao = gl.createVertexArray();
    const vbo = gl.createBuffer();
    const texture = gl.createTexture();
    if (!vao || !vbo || !texture) return false;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.bufferData(gl.ARRAY_BUFFER, this.vertexData.byteLength, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, VERTEX_FLOATS * 4, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, VERTEX_FLOATS * 4, 8);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, VERTEX_FLOATS * 4, 16);
    gl.bindVertexArray(null);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, this.atlas.canvas);
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    this.program = program;
    this.vao = vao;
    this.vbo = vbo;
    this.texture = texture;
    return true;
  }

  resize(cssWidth: number, cssHeight: number, dpr: number): void {
    const ratio = Math.min(2, Math.max(1, dpr));
    const width = Math.max(1, Math.round(cssWidth * ratio));
    const height = Math.max(1, Math.round(cssHeight * ratio));
    this.cssWidth = Math.max(1, cssWidth);
    this.cssHeight = Math.max(1, cssHeight);
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
    this.deviceWidth = width;
    this.deviceHeight = height;
    if (this.gl) this.gl.viewport(0, 0, width, height);
  }

  private toClipX(worldX: number, scale: number, offsetX: number): number {
    return ((worldX * scale + offsetX) / this.cssWidth) * 2 - 1;
  }

  private toClipY(worldY: number, scale: number, offsetY: number): number {
    return 1 - ((worldY * scale + offsetY) / this.cssHeight) * 2;
  }

  private entityFrame(
    visual: EntityVisual,
    prev: Float32Array,
    current: Float32Array,
    alpha: number,
    tick: number,
  ): number {
    if (visual.frames <= 1) return 0;
    const engineFrame = this.animationFrames.get(visual.entityId);
    if (engineFrame !== undefined && engineFrame < visual.frames) return engineFrame;
    const o = visual.stateIndex * 8;
    const pvx = prev[o + 3] ?? 0;
    const cvx = current[o + 3] ?? pvx;
    const vx = pvx + (cvx - pvx) * alpha;
    const pvy = prev[o + 4] ?? 0;
    const cvy = current[o + 4] ?? pvy;
    const vy = pvy + (cvy - pvy) * alpha;
    if (visual.isPlayer && visual.frames >= 5) {
      if (vy < -30) return 3;
      if (vy > 40) return 4;
      if (Math.abs(vx) > 15) return 1 + (Math.floor(tick / 6) % 2);
      return 0;
    }
    if (visual.isEnemy && visual.frames >= 2) return Math.floor(tick / 10) % 2;
    return 0;
  }

  private emitParticle(
    x: number,
    y: number,
    vx: number,
    vy: number,
    tick: number,
    life: number,
    size: number,
    color: [number, number, number],
  ): void {
    const particle = this.particles[this.nextParticle];
    this.nextParticle = (this.nextParticle + 1) % this.particles.length;
    if (!particle) return;
    particle.active = true;
    particle.x = x;
    particle.y = y;
    particle.vx = vx;
    particle.vy = vy;
    particle.born = tick;
    particle.life = life;
    particle.size = size;
    particle.color = color;
  }

  /** Basic juice: golden burst on coin collect, dust puff on landing. */
  private spawnBurst(
    x: number,
    y: number,
    tick: number,
    count: number,
    gold: boolean,
  ): void {
    for (let i = 0; i < count; i += 1) {
      const angle = ((-0.5 + (i + 0.5) / count) * Math.PI) / 1.4;
      const speed = gold ? 1.6 + (i % 3) * 0.35 : 0.9 + (i % 2) * 0.3;
      const color: [number, number, number] = gold
        ? i % 2 === 0
          ? [1, 0.78, 0.25]
          : [1, 0.93, 0.62]
        : [0.78, 0.85, 0.98];
      this.emitParticle(
        x,
        y,
        Math.sin(angle) * speed,
        -Math.cos(angle) * speed,
        tick,
        gold ? 26 : 18,
        gold ? 4 : 3,
        color,
      );
    }
  }

  spawnCollectBurst(prev: Float32Array, current: Float32Array, tick: number): void {
    if (this.playerStateIndex === null) return;
    const o = this.playerStateIndex * 8;
    const x = current[o + 1] ?? prev[o + 1] ?? 0;
    const y = current[o + 2] ?? prev[o + 2] ?? 0;
    void x;
    void y;
    void tick;
  }

  private updateParticles(
    prev: Float32Array,
    current: Float32Array,
    alpha: number,
    tick: number,
  ): void {
    if (this.playerStateIndex !== null) {
      const o = this.playerStateIndex * 8;
      const pvy = prev[o + 4] ?? 0;
      const cvy = current[o + 4] ?? pvy;
      const vy = pvy + (cvy - pvy) * alpha;
      if (this.lastPlayerVy > 140 && Math.abs(vy) < 12) {
        const px = (prev[o + 1] ?? 0) + ((current[o + 1] ?? 0) - (prev[o + 1] ?? 0)) * alpha;
        const py = (prev[o + 2] ?? 0) + ((current[o + 2] ?? 0) - (prev[o + 2] ?? 0)) * alpha;
        void px;
        void py;
        void tick;
      }
      this.lastPlayerVy = vy;
      const pvx = prev[o + 3] ?? 0;
      const cvx = current[o + 3] ?? pvx;
      this.lastPlayerVx = pvx + (cvx - pvx) * alpha;
    }
  }

  /** Runner juice: pooled screen-space speed lines drawn at high speed. */
  private emitSpeedLinesWebGL(
    data: Float32Array,
    vertexCount: number,
    tick: number,
  ): number {
    if (!this.runnerMode || Math.abs(this.lastPlayerVx) <= 180) return vertexCount;
    const ratio = Math.min(1, (Math.abs(this.lastPlayerVx) - 180) / 160);
    for (let i = 0; i < 12; i += 1) {
      if (vertexCount + 6 > MAX_VERTICES) break;
      const y = (((i * 37) % 100) / 100) * 2 - 1;
      const phase = ((tick * 0.055 * (0.6 + ratio) + i * 0.173) % 1.3) - 1.25;
      const len = 0.1 + 0.18 * ratio + (i % 3) * 0.03;
      const x1 = phase;
      const x2 = phase + len;
      const y1 = y;
      const y2 = y + 0.006;
      const alpha = -(0.1 + 0.16 * ratio);
      for (let q = 0; q < 6; q += 1) {
        const ux = QUAD_ORDER[q]![0];
        const uy = QUAD_ORDER[q]![1];
        const vo = vertexCount * VERTEX_FLOATS;
        data[vo] = ux === 0 ? x1 : x2;
        data[vo + 1] = uy === 0 ? y1 : y2;
        data[vo + 2] = 0;
        data[vo + 3] = 0;
        data[vo + 4] = 0.86;
        data[vo + 5] = 0.94;
        data[vo + 6] = 1;
        data[vo + 7] = alpha;
        vertexCount += 1;
      }
    }
    return vertexCount;
  }

  private drawSpeedLines2D(ctx: CanvasRenderingContext2D, tick: number): void {
    if (!this.runnerMode || Math.abs(this.lastPlayerVx) <= 180) return;
    const ratio = Math.min(1, (Math.abs(this.lastPlayerVx) - 180) / 160);
    ctx.save();
    ctx.strokeStyle = `rgba(220, 238, 255, ${(0.14 + 0.22 * ratio).toFixed(3)})`;
    ctx.lineWidth = 1.5;
    for (let i = 0; i < 12; i += 1) {
      const y = (((i * 41) % 100) / 100) * this.cssHeight;
      const phase = ((tick * 0.055 * (0.6 + ratio) + i * 0.193) % 1.3) - 1.25;
      const x = phase * this.cssWidth;
      const len = (0.08 + 0.14 * ratio) * this.cssWidth;
      ctx.beginPath();
      ctx.moveTo(x, y);
      ctx.lineTo(x + len, y);
      ctx.stroke();
    }
    ctx.restore();
  }

  setFrameEffects(particles: Float32Array, count: number, fx: Float32Array): void {
    this.engineParticles = particles;
    this.engineParticleCount = Math.min(2048, Math.max(0, count));
    this.engineFx = fx;
  }

  render(
    prev: Float32Array,
    current: Float32Array,
    alpha: number,
    tick: number,
  ): void {
    if (this.destroyed) return;
    let scale: number;
    let offsetX: number;
    let offsetY: number;
    const cameraActive =
      this.sceneWidth > 960 ||
      this.sceneHeight > 540 ||
      this.cameraX !== 0 ||
      this.cameraY !== 0 ||
      Math.abs(this.cameraZoom - 1) > 0.001 ||
      this.cameraShakeX !== 0 ||
      this.cameraShakeY !== 0;
    if (cameraActive) {
      scale = (this.cssHeight / this.sceneHeight) * this.cameraZoom;
      offsetX = -(this.cameraX + this.cameraShakeX) * scale;
      offsetY = -(this.cameraY + this.cameraShakeY) * scale;
    } else {
      scale = Math.min(this.cssWidth / this.sceneWidth, this.cssHeight / this.sceneHeight);
      offsetX = (this.cssWidth - this.sceneWidth * scale) / 2;
      offsetY = (this.cssHeight - this.sceneHeight * scale) / 2;
    }
    const backgroundOffsetX = this.backgroundRect ? -(this.cameraX + this.cameraShakeX) * 0.35 : 0;
    if (this.ySort && this.entities.length > 1) {
      const feetY = (visual: EntityVisual): number => {
        const o = visual.stateIndex * 8;
        const py = prev[o + 2] ?? visual.y;
        const cy = current[o + 2] ?? py;
        const y = py + (cy - py) * alpha;
        const psy = prev[o + 7] ?? visual.scaleY;
        const csy = current[o + 7] ?? psy;
        return y + visual.rect.height * (psy + (csy - psy) * alpha);
      };
      const sorted = this.entities
        .map((visual, index) => ({ visual, index, foot: feetY(visual) }))
        .sort(
          (a, b) =>
            a.visual.layer - b.visual.layer ||
            a.foot - b.foot ||
            a.visual.entityId - b.visual.entityId ||
            a.index - b.index,
        );
      this.entities = sorted.map((entry) => entry.visual);
    }
    this.updateParticles(prev, current, alpha, tick);
    if (this.gl) {
      this.renderWebGL(prev, current, alpha, tick, scale, offsetX, offsetY, backgroundOffsetX);
    } else if (this.ctx2d) {
      this.renderCanvas2D(prev, current, alpha, tick, scale, offsetX, offsetY, backgroundOffsetX);
    }
  }

  private renderWebGL(
    prev: Float32Array,
    current: Float32Array,
    alpha: number,
    tick: number,
    worldScale: number,
    offsetX: number,
    offsetY: number,
    backgroundOffsetX: number,
  ): void {
    const gl = this.gl;
    if (!gl || !this.program || !this.vao || !this.vbo || !this.texture) return;
    gl.viewport(0, 0, this.deviceWidth, this.deviceHeight);
    gl.clearColor(this.sceneBackground[0], this.sceneBackground[1], this.sceneBackground[2], 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    const data = this.vertexData;
    let vertexCount = 0;
    const aw = this.atlas.width;
    const ah = this.atlas.height;
    const whiteR = 1;
    const whiteG = 1;
    const whiteB = 1;
    if (this.backgroundRect) {
      const bg = this.backgroundRect;
      const viewW = this.cssWidth / worldScale;
      const startK = Math.floor((this.cameraX - backgroundOffsetX) / this.sceneWidth) - 1;
      const endK = Math.ceil((this.cameraX + viewW - backgroundOffsetX) / this.sceneWidth) + 1;
      const u1 = bg.x / aw;
      const v1 = bg.y / ah;
      const u2 = (bg.x + bg.width) / aw;
      const v2 = (bg.y + bg.height) / ah;
      for (let k = startK; k <= endK && vertexCount + 6 <= MAX_VERTICES; k += 1) {
        const bx = backgroundOffsetX + k * this.sceneWidth;
        const x1 = this.toClipX(bx, worldScale, offsetX);
        const y1 = this.toClipY(0, worldScale, offsetY);
        const x2 = this.toClipX(bx + this.sceneWidth, worldScale, offsetX);
        const y2 = this.toClipY(this.sceneHeight, worldScale, offsetY);
        for (const [ux, uy] of QUAD_ORDER) {
          const o = vertexCount * VERTEX_FLOATS;
          data[o] = ux === 0 ? x1 : x2;
          data[o + 1] = uy === 0 ? y1 : y2;
          data[o + 2] = ux === 0 ? u1 : u2;
          data[o + 3] = uy === 0 ? v1 : v2;
          data[o + 4] = 0.55;
          data[o + 5] = 0.55;
          data[o + 6] = 0.62;
          data[o + 7] = 1;
          vertexCount += 1;
        }
      }
    }
    const emitTiles = (foreground: boolean): void => {
      for (const tile of this.tiles) {
        if (tile.foreground !== foreground) continue;
        if (vertexCount + 6 > MAX_VERTICES) break;
        const tileX = tile.x + this.cameraX * (1 - tile.parallaxX);
        const x1 = this.toClipX(tileX, worldScale, offsetX);
        const y1 = this.toClipY(tile.y, worldScale, offsetY);
        const x2 = this.toClipX(tileX + tile.size, worldScale, offsetX);
        const y2 = this.toClipY(tile.y + tile.size, worldScale, offsetY);
        const u1 = tile.rect.x / aw;
        const v1 = tile.rect.y / ah;
        const u2 = (tile.rect.x + tile.rect.width) / aw;
        const v2 = (tile.rect.y + tile.rect.height) / ah;
        for (const [ux, uy] of QUAD_ORDER) {
          const o = vertexCount * VERTEX_FLOATS;
          data[o] = ux === 0 ? x1 : x2;
          data[o + 1] = uy === 0 ? y1 : y2;
          data[o + 2] = ux === 0 ? u1 : u2;
          data[o + 3] = uy === 0 ? v1 : v2;
          data[o + 4] = whiteR;
          data[o + 5] = whiteG;
          data[o + 6] = whiteB;
          data[o + 7] = tile.opacity;
          vertexCount += 1;
        }
      }
    };
    emitTiles(false);
    // Entities with rotation need per-vertex rotation; emit directly.
    for (const visual of this.entities) {
      const o = visual.stateIndex * 8;
      const px = prev[o + 1] ?? visual.x;
      const py = prev[o + 2] ?? visual.y;
      const cx = current[o + 1] ?? px;
      const cy = current[o + 2] ?? py;
      const x = px + (cx - px) * alpha;
      const y = py + (cy - py) * alpha;
      const pr = prev[o + 5] ?? visual.rotation;
      const cr = current[o + 5] ?? pr;
      const rotation = pr + (cr - pr) * alpha;
      const psx = prev[o + 6] ?? visual.scaleX;
      const csx = current[o + 6] ?? psx;
      const sx = psx + (csx - psx) * alpha;
      const psy = prev[o + 7] ?? visual.scaleY;
      const csy = current[o + 7] ?? psy;
      const sy = psy + (csy - psy) * alpha;
      const width = (visual.rect.width / visual.frames) * sx;
      const height = visual.rect.height * sy;
      if (vertexCount + 6 > MAX_VERTICES) break;
      const fxOff = visual.stateIndex * 5;
      const fxOpacity = this.engineFx[fxOff] ?? 1;
      const fxAlpha = this.engineFx[fxOff + 4] ?? 0;
      const frame = this.entityFrame(visual, prev, current, alpha, tick);
      const frameWidth = visual.rect.width / visual.frames;
      const srcX = visual.rect.x + frame * frameWidth;
      const srcW = frameWidth;
      const u1 = srcX / aw;
      const v1 = visual.rect.y / ah;
      const u2 = (srcX + srcW) / aw;
      const v2 = (visual.rect.y + visual.rect.height) / ah;
      const centerX = x + width / 2;
      const centerY = y + height / 2;
      const angle = (rotation * Math.PI) / 180;
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      for (const [ux, uy] of QUAD_ORDER) {
        const wx = ux === 0 ? x : x + width;
        const wy = uy === 0 ? y : y + height;
        const dx = wx - centerX;
        const dy = wy - centerY;
        const rx = rotation === 0 ? wx : centerX + dx * cos - dy * sin;
        const ry = rotation === 0 ? wy : centerY + dx * sin + dy * cos;
        const vo = vertexCount * VERTEX_FLOATS;
        data[vo] = this.toClipX(rx, worldScale, offsetX);
        data[vo + 1] = this.toClipY(ry, worldScale, offsetY);
        data[vo + 2] = ux === 0 ? u1 : u2;
        data[vo + 3] = uy === 0 ? v1 : v2;
        data[vo + 4] = visual.tint[0];
        data[vo + 5] = visual.tint[1];
        data[vo + 6] = visual.tint[2];
        data[vo + 7] = visual.opacity * fxOpacity;
        vertexCount += 1;
      }
      if (fxAlpha > 0.001 && vertexCount + 6 <= MAX_VERTICES) {
        for (const [ux, uy] of QUAD_ORDER) {
          const wx = ux === 0 ? x : x + width;
          const wy = uy === 0 ? y : y + height;
          const dx = wx - centerX;
          const dy = wy - centerY;
          const rx = rotation === 0 ? wx : centerX + dx * cos - dy * sin;
          const ry = rotation === 0 ? wy : centerY + dx * sin + dy * cos;
          const vo = vertexCount * VERTEX_FLOATS;
          data[vo] = this.toClipX(rx, worldScale, offsetX);
          data[vo + 1] = this.toClipY(ry, worldScale, offsetY);
          data[vo + 2] = 0;
          data[vo + 3] = 0;
          data[vo + 4] = this.engineFx[fxOff + 1] ?? 1;
          data[vo + 5] = this.engineFx[fxOff + 2] ?? 1;
          data[vo + 6] = this.engineFx[fxOff + 3] ?? 1;
          data[vo + 7] = -fxAlpha;
          vertexCount += 1;
        }
      }
    }
    emitTiles(true);
    for (let pi = 0; pi < this.engineParticleCount; pi += 1) {
      if (vertexCount + 6 > MAX_VERTICES) break;
      const po = pi * 7;
      const p = this.engineParticles;
      const px = p[po] ?? 0;
      const py = p[po + 1] ?? 0;
      const size = Math.max(0.5, p[po + 2] ?? 2);
      const x1 = this.toClipX(px - size / 2, worldScale, offsetX);
      const x2 = this.toClipX(px + size / 2, worldScale, offsetX);
      const y1 = this.toClipY(py - size / 2, worldScale, offsetY);
      const y2 = this.toClipY(py + size / 2, worldScale, offsetY);
      for (const [ux, uy] of QUAD_ORDER) {
        const vo = vertexCount * VERTEX_FLOATS;
        data[vo] = ux === 0 ? x1 : x2;
        data[vo + 1] = uy === 0 ? y1 : y2;
        data[vo + 2] = 0;
        data[vo + 3] = 0;
        data[vo + 4] = p[po + 3] ?? 1;
        data[vo + 5] = p[po + 4] ?? 1;
        data[vo + 6] = p[po + 5] ?? 1;
        data[vo + 7] = -(p[po + 6] ?? 1);
        vertexCount += 1;
      }
    }
    vertexCount = this.emitSpeedLinesWebGL(data, vertexCount, tick);
    if (vertexCount === 0) {
      this.lastDrawCalls = 0;
      return;
    }
    gl.useProgram(this.program);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data.subarray(0, vertexCount * VERTEX_FLOATS));
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.drawArrays(gl.TRIANGLES, 0, vertexCount);
    gl.bindVertexArray(null);
    this.lastDrawCalls = 1;
  }

  private renderCanvas2D(
    prev: Float32Array,
    current: Float32Array,
    alpha: number,
    tick: number,
    worldScale: number,
    offsetX: number,
    offsetY: number,
    backgroundOffsetX: number,
  ): void {
    const ctx = this.ctx2d;
    if (!ctx) return;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, this.deviceWidth, this.deviceHeight);
    ctx.fillStyle = `rgb(${Math.round(this.sceneBackground[0] * 255)}, ${Math.round(
      this.sceneBackground[1] * 255,
    )}, ${Math.round(this.sceneBackground[2] * 255)})`;
    ctx.fillRect(0, 0, this.deviceWidth, this.deviceHeight);
    const ratio = this.deviceWidth / this.cssWidth;
    ctx.setTransform(ratio, 0, 0, ratio, offsetX * ratio, offsetY * ratio);
    ctx.imageSmoothingEnabled = false;
    let calls = 0;
    if (this.backgroundRect) {
      const bg = this.backgroundRect;
      const viewW = this.cssWidth / worldScale;
      const startK = Math.floor((this.cameraX - backgroundOffsetX) / this.sceneWidth) - 1;
      const endK = Math.ceil((this.cameraX + viewW - backgroundOffsetX) / this.sceneWidth) + 1;
      ctx.globalAlpha = 0.55;
      for (let k = startK; k <= endK; k += 1) {
        const bx = backgroundOffsetX + k * this.sceneWidth;
        ctx.drawImage(
          this.atlas.canvas,
          bg.x,
          bg.y,
          bg.width,
          bg.height,
          bx * worldScale,
          0,
          this.sceneWidth * worldScale,
          this.sceneHeight * worldScale,
        );
        calls += 1;
      }
      ctx.globalAlpha = 1;
    }
    const drawTiles = (foreground: boolean): void => {
      for (const tile of this.tiles) {
        if (tile.foreground !== foreground) continue;
        const r = tile.rect;
        const tileX = tile.x + this.cameraX * (1 - tile.parallaxX);
        ctx.globalAlpha = tile.opacity;
        ctx.drawImage(
          this.atlas.canvas,
          r.x,
          r.y,
          r.width,
          r.height,
          tileX * worldScale,
          tile.y * worldScale,
          tile.size * worldScale,
          tile.size * worldScale,
        );
        calls += 1;
      }
      ctx.globalAlpha = 1;
    };
    drawTiles(false);
    for (const visual of this.entities) {
      const o = visual.stateIndex * 8;
      const px = prev[o + 1] ?? visual.x;
      const py = prev[o + 2] ?? visual.y;
      const cx = current[o + 1] ?? px;
      const cy = current[o + 2] ?? py;
      const x = px + (cx - px) * alpha;
      const y = py + (cy - py) * alpha;
      const pr = prev[o + 5] ?? visual.rotation;
      const cr = current[o + 5] ?? pr;
      const rotation = pr + (cr - pr) * alpha;
      const psx = prev[o + 6] ?? visual.scaleX;
      const csx = current[o + 6] ?? psx;
      const sx = psx + (csx - psx) * alpha;
      const psy = prev[o + 7] ?? visual.scaleY;
      const csy = current[o + 7] ?? psy;
      const sy = psy + (csy - psy) * alpha;
      const width = (visual.rect.width / visual.frames) * sx;
      const height = visual.rect.height * sy;
      const frame = this.entityFrame(visual, prev, current, alpha, tick);
      const frameWidth = visual.rect.width / visual.frames;
      const r = {
        x: visual.rect.x + frame * frameWidth,
        y: visual.rect.y,
        width: frameWidth,
        height: visual.rect.height,
      };
      const fxOff = visual.stateIndex * 5;
      const fxOpacity = this.engineFx[fxOff] ?? 1;
      const fxAlpha = this.engineFx[fxOff + 4] ?? 0;
      ctx.save();
      ctx.globalAlpha = visual.opacity * fxOpacity;
      ctx.translate((x + width / 2) * worldScale, (y + height / 2) * worldScale);
      if (rotation !== 0) ctx.rotate((rotation * Math.PI) / 180);
      ctx.drawImage(
        this.atlas.canvas,
        r.x,
        r.y,
        r.width,
        r.height,
        (-width * worldScale) / 2,
        (-height * worldScale) / 2,
        width * worldScale,
        height * worldScale,
      );
      if (fxAlpha > 0.001) {
        ctx.globalAlpha = fxAlpha;
        ctx.fillStyle = `rgb(${Math.round((this.engineFx[fxOff + 1] ?? 1) * 255)}, ${Math.round(
          (this.engineFx[fxOff + 2] ?? 1) * 255,
        )}, ${Math.round((this.engineFx[fxOff + 3] ?? 1) * 255)})`;
        ctx.fillRect(
          (-width * worldScale) / 2,
          (-height * worldScale) / 2,
          width * worldScale,
          height * worldScale,
        );
      }
      ctx.restore();
      calls += 1;
    }
    drawTiles(true);
    for (let pi = 0; pi < this.engineParticleCount; pi += 1) {
      const po = pi * 7;
      const p = this.engineParticles;
      const px = p[po] ?? 0;
      const py = p[po + 1] ?? 0;
      const size = Math.max(0.5, p[po + 2] ?? 2);
      ctx.globalAlpha = Math.max(0, Math.min(1, p[po + 6] ?? 1));
      ctx.fillStyle = `rgb(${Math.round((p[po + 3] ?? 1) * 255)}, ${Math.round(
        (p[po + 4] ?? 1) * 255,
      )}, ${Math.round((p[po + 5] ?? 1) * 255)})`;
      ctx.fillRect(
        (px - size / 2) * worldScale,
        (py - size / 2) * worldScale,
        size * worldScale,
        size * worldScale,
      );
    }
    ctx.globalAlpha = 1;
    this.drawSpeedLines2D(ctx, tick);
    this.lastDrawCalls = calls;
  }

  destroy(): void {
    this.destroyed = true;
    const gl = this.gl;
    if (!gl) return;
    if (this.texture) gl.deleteTexture(this.texture);
    if (this.program) gl.deleteProgram(this.program);
    if (this.vbo) gl.deleteBuffer(this.vbo);
    if (this.vao) gl.deleteVertexArray(this.vao);
  }
}

export interface RuntimeAudioBridge {
  updateSettings(settings: AudioBusSettings): void;
  isUnlocked(): boolean;
  playSfx(clip: string, volume: number, pan?: number): void;
  stopSfx(clip: string): void;
  playMusic(clip: string, crossfade: number): void;
  stopMusic(crossfade: number): void;
  syncEmitters(list: EmitterSoundState[]): void;
}

/** Owns the fixed-step loop, input listeners and stats reporting. */
export interface RenderCamera {
  x: number;
  y: number;
  zoom: number;
  shakeX: number;
  shakeY: number;
}

export class RuntimeShell {
  private readonly canvas: HTMLCanvasElement;
  private readonly engine: RuntimeEngine;
  private readonly renderer: RuntimeRenderer;
  private readonly prev: Float32Array;
  private readonly current: Float32Array;
  private prevCamera: RenderCamera = { x: 0, y: 0, zoom: 1, shakeX: 0, shakeY: 0 };
  private curCamera: RenderCamera = { x: 0, y: 0, zoom: 1, shakeX: 0, shakeY: 0 };
  private readonly keys = new Set<string>();
  private raf = 0;
  private lastTime = 0;
  private accumulator = 0;
  private fpsFrames = 0;
  private fpsElapsed = 0;
  private frameWorkTotal = 0;
  private frameMs = 0;
  private fps = 0;
  private tickMs = 0;
  private statsLast = 0;
  private lastScene = -1;
  private lastCoinValue = 0;
  private disposed = false;
  private readonly onStats: (stats: RuntimeStats) => void;
  private readonly onCamera?: (camera: RenderCamera) => void;
  private readonly audio?: RuntimeAudioBridge;
  private lastSoundSerial = 0;
  private lastStopSerial = 0;
  private lastAudioScene = -1;
  private lastSceneMusicClip: string | null = null;
  private readonly emitterScratch: EmitterSoundState[] = [];
  private scriptHost: ScriptHost | null = null;
  private scriptFailed = false;
  private readonly scriptHooks?: RuntimeScriptHooks;
  private pointerDown = false;
  private keyFire = false;
  private padFire = false;
  private padAimX = 0;
  private padAimY = 0;
  private gamepadTimer: number | null = null;

  private readonly pointerMove = (event: PointerEvent): void => {
    const world = this.pointerWorld(event);
    if (world) this.engine.aimAt(world[0], world[1]);
    this.padAimX = 0;
    this.padAimY = 0;
  };

  private readonly pointerDownHandler = (event: PointerEvent): void => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    const world = this.pointerWorld(event);
    if (world) this.engine.aimAt(world[0], world[1]);
    this.pointerDown = true;
    this.padAimX = 0;
    this.padAimY = 0;
    this.syncFire();
    try {
      this.canvas.setPointerCapture(event.pointerId);
    } catch {
      // Pointer capture is optional (older browsers).
    }
  };

  private readonly pointerUpHandler = (): void => {
    this.pointerDown = false;
    this.syncFire();
  };

  private syncFire(): void {
    this.engine.setFire(this.pointerDown || this.keyFire || this.padFire ? 1 : 0);
  }

  private pollGamepad(): void {
    if (this.disposed || typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') {
      return;
    }
    let pad: Gamepad | null = null;
    try {
      const pads = navigator.getGamepads() || [];
      for (const candidate of pads) {
        if (candidate) {
          pad = candidate;
          break;
        }
      }
    } catch {
      pad = null;
    }
    if (!pad) {
      if (this.padFire) {
        this.padFire = false;
        this.syncFire();
      }
      return;
    }
    const ax = pad.axes[2] ?? 0;
    const ay = pad.axes[3] ?? 0;
    if (ax * ax + ay * ay > 0.09) {
      this.padAimX = ax;
      this.padAimY = ay;
      this.engine.setAim(ax, ay);
    }
    const trigger = pad.buttons[7];
    const fire =
      (trigger?.value ?? 0) > 0.25 ||
      Boolean(trigger?.pressed) ||
      Boolean(pad.buttons[5]?.pressed);
    if (fire !== this.padFire) {
      this.padFire = fire;
      this.syncFire();
    }
    const axisX = pad.axes[0] ?? 0;
    const axisY = pad.axes[1] ?? 0;
    const padStates: Array<[string, boolean]> = [
      ['PadLeft', axisX < -0.35 || Boolean(pad.buttons[14]?.pressed)],
      ['PadRight', axisX > 0.35 || Boolean(pad.buttons[15]?.pressed)],
      ['PadUp', axisY < -0.35 || Boolean(pad.buttons[12]?.pressed)],
      ['PadDown', axisY > 0.35 || Boolean(pad.buttons[13]?.pressed)],
      ['PadJump', Boolean(pad.buttons[0]?.pressed)],
      ['PadDash', Boolean(pad.buttons[2]?.pressed) || Boolean(pad.buttons[1]?.pressed)],
      ['PadRun', Boolean(pad.buttons[4]?.pressed) || Boolean(pad.buttons[6]?.pressed)],
    ];
    let changed = false;
    for (const [code, active] of padStates) {
      if (active && !this.keys.has(code)) {
        this.keys.add(code);
        changed = true;
      } else if (!active && this.keys.has(code)) {
        this.keys.delete(code);
        changed = true;
      }
    }
    if (changed) this.engine.setInput(runtimeControlMask(this.keys));
  }

  private pointerWorld(event: PointerEvent): [number, number] | null {
    const scene = this.engine.data.scenes[this.engine.activeScene()];
    if (!scene) return null;
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    const px = event.clientX - rect.left;
    const py = event.clientY - rect.top;
    const camX = this.engine.cameraX();
    const camY = this.engine.cameraY();
    const zoom = this.engine.cameraZoom();
    if (camX !== 0 || camY !== 0 || Math.abs(zoom - 1) > 0.001) {
      const scale = (rect.height / Math.max(1, scene.height)) * zoom;
      return [(px + camX * scale) / scale, (py + camY * scale) / scale];
    }
    const scale = Math.min(
      rect.width / Math.max(1, scene.width),
      rect.height / Math.max(1, scene.height),
    );
    const offsetX = (rect.width - scene.width * scale) / 2;
    const offsetY = (rect.height - scene.height * scale) / 2;
    return [(px - offsetX) / scale, (py - offsetY) / scale];
  }

  constructor(
    canvas: HTMLCanvasElement,
    engine: RuntimeEngine,
    renderer: RuntimeRenderer,
    onStats: (stats: RuntimeStats) => void,
    onCamera?: (camera: RenderCamera) => void,
    audio?: RuntimeAudioBridge,
    scriptHooks?: RuntimeScriptHooks,
  ) {
    this.canvas = canvas;
    this.engine = engine;
    this.renderer = renderer;
    this.onStats = onStats;
    this.onCamera = onCamera;
    this.audio = audio;
    this.scriptHooks = scriptHooks;
    if (this.audio) {
      const baked = this.engine.data.audio;
      const settings: AudioBusSettings = {
        ...defaultAudioBusSettings(),
        ...(baked ?? {}),
      };
      this.audio.updateSettings(settings);
    }
    const length = engine.stateLen();
    this.prev = new Float32Array(length);
    this.current = new Float32Array(length);
    this.readState(this.current);
    this.prev.set(this.current);
    this.curCamera = this.readCamera();
    this.prevCamera = { ...this.curCamera };
    this.attachInput();
    this.initScriptHost();
  }

  private initScriptHost(): void {
    const scripts = this.engine.data.behaviours
      .filter((behaviour) => Boolean(behaviour.script?.code))
      .map((behaviour) => ({
        id: behaviour.id ?? 0,
        owner: behaviour.owner,
        name: behaviour.name,
        code: behaviour.script?.code ?? '',
      }));
    if (scripts.length === 0) return;
    const entities = this.engine.data.scenes.flatMap((scene) =>
      scene.entities.map((entity) => ({ id: entity.id, name: entity.name })),
    );
    const scenes = this.engine.data.scenes.map((scene) => ({ id: scene.id, name: scene.name }));
    this.scriptHost = new ScriptHost(
      {
        apiVersion: this.engine.data.gameApiVersion ?? 1,
        dev: true,
        scripts,
        variables: this.engine.variablesJson(),
        entities,
        scenes,
      },
      {
        onActions: (actionsJson) => {
          if (this.disposed || this.scriptFailed) return;
          this.engine.scriptActions(actionsJson);
          this.readState(this.current);
        },
        onError: (error) => {
          if (this.disposed) return;
          this.scriptFailed = true;
          this.stop();
          this.scriptHooks?.onScriptError?.(error);
        },
        onLogs: (logs) => this.scriptHooks?.onScriptLogs?.(logs),
        onReady: () => this.scriptHooks?.onScriptReady?.(),
      },
    );
  }

  private pumpScripts(): void {
    if (!this.scriptHost || this.scriptFailed || !this.scriptHost.canFrame()) return;
    const events = this.engine.scriptEvents();
    if (events === '[]') return;
    this.scriptHost.frame(events, this.engine.variablesJson());
  }

  private readCamera(): RenderCamera {
    return {
      x: this.engine.cameraX(),
      y: this.engine.cameraY(),
      zoom: this.engine.cameraZoom(),
      shakeX: this.engine.cameraShakeX(),
      shakeY: this.engine.cameraShakeY(),
    };
  }

  private pixelPerfectCamera(): boolean {
    const scene = this.engine.data.scenes[this.engine.activeScene()];
    return scene?.camera?.pixelPerfect ?? true;
  }

  private interpolatedCamera(alpha: number): RenderCamera {
    const prev = this.prevCamera;
    const cur = this.curCamera;
    const lerp = (a: number, b: number) => a + (b - a) * alpha;
    const cam: RenderCamera = {
      x: lerp(prev.x, cur.x),
      y: lerp(prev.y, cur.y),
      zoom: lerp(prev.zoom, cur.zoom),
      shakeX: lerp(prev.shakeX, cur.shakeX),
      shakeY: lerp(prev.shakeY, cur.shakeY),
    };
    if (this.pixelPerfectCamera()) {
      cam.x = Math.round(cam.x);
      cam.y = Math.round(cam.y);
    }
    return cam;
  }

  private syncCameraToRenderer(alpha: number): void {
    this.renderer.setCamera(this.interpolatedCamera(alpha));
    this.onCamera?.({ ...this.curCamera });
  }

  private resetCameraInterpolation(): void {
    this.curCamera = this.readCamera();
    this.prevCamera = { ...this.curCamera };
  }

  private readState(target: Float32Array): void {
    const source = this.engine.stateFloats();
    const count = Math.min(target.length, source.length);
    for (let i = 0; i < count; i += 1) target[i] = source[i] ?? 0;
  }

  private readonly press = (event: KeyboardEvent): void => {
    const target = event.target;
    if (
      target instanceof HTMLElement &&
      (['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName) ||
        target.isContentEditable)
    ) {
      return;
    }
    if (!GAME_CODES.has(event.code)) return;
    event.preventDefault();
    this.keys.add(event.code);
    this.engine.setInput(runtimeControlMask(this.keys));
    if (event.code === 'Space') {
      this.keyFire = true;
      this.syncFire();
    }
  };

  private readonly release = (event: KeyboardEvent): void => {
    if (!this.keys.has(event.code)) return;
    this.keys.delete(event.code);
    this.engine.setInput(runtimeControlMask(this.keys));
    if (event.code === 'Space') {
      this.keyFire = false;
      this.syncFire();
    }
  };

  private readonly clearKeys = (): void => {
    this.keys.clear();
    this.engine.setInput(0);
    this.pointerDown = false;
    this.keyFire = false;
    this.padFire = false;
    this.syncFire();
  };

  private attachInput(): void {
    window.addEventListener('keydown', this.press);
    window.addEventListener('keyup', this.release);
    window.addEventListener('blur', this.clearKeys);
    this.canvas.style.touchAction = 'none';
    this.canvas.addEventListener('pointermove', this.pointerMove);
    this.canvas.addEventListener('pointerdown', this.pointerDownHandler);
    this.canvas.addEventListener('pointerup', this.pointerUpHandler);
    this.canvas.addEventListener('pointercancel', this.pointerUpHandler);
    this.canvas.addEventListener('pointerleave', this.pointerUpHandler);
    this.gamepadTimer = window.setInterval(() => this.pollGamepad(), 120);
  }

  private detachInput(): void {
    window.removeEventListener('keydown', this.press);
    window.removeEventListener('keyup', this.release);
    window.removeEventListener('blur', this.clearKeys);
    this.canvas.removeEventListener('pointermove', this.pointerMove);
    this.canvas.removeEventListener('pointerdown', this.pointerDownHandler);
    this.canvas.removeEventListener('pointerup', this.pointerUpHandler);
    this.canvas.removeEventListener('pointercancel', this.pointerUpHandler);
    this.canvas.removeEventListener('pointerleave', this.pointerUpHandler);
    if (this.gamepadTimer !== null) {
      window.clearInterval(this.gamepadTimer);
      this.gamepadTimer = null;
    }
  }

  private syncAnimationFrames(): void {
    const count = this.engine.animationCount();
    const frames = new Map<number, number>();
    for (let i = 0; i < count; i += 1) {
      const owner = this.engine.animationOwner(i);
      if (owner > 0) frames.set(owner, this.engine.animationFrame(i));
    }
    this.renderer.setAnimationFrames(frames);
  }

  private syncFrameEffects(): void {
    this.renderer.setFrameEffects(
      this.engine.particleFloats(),
      this.engine.particleCount(),
      this.engine.fxFloats(),
    );
  }

  private collectStats(fps: number, frameMs: number, tickMs: number): RuntimeStats {
    const count = this.engine.variableCount();
    const variables: number[] = [];
    for (let i = 0; i < count; i += 1) {
      variables.push(this.engine.variableValue(i));
    }
    return {
      fps,
      frameMs,
      tickMs,
      drawCalls: this.renderer.lastDrawCalls,
      tickCount: this.engine.tickCount(),
      tickHash: this.engine.tickHash(),
      entityCount: Math.floor(this.current.length / 8),
      playerX: this.current[1] ?? 0,
      playerY: this.current[2] ?? 0,
      renderer: this.renderer.kind,
      variables,
      goalReached: this.engine.goalReached(),
      soundSerial: this.engine.soundSerial(),
      lastSound: this.engine.lastSound(),
      playerHealth: this.engine.playerHealth(),
      playerMaxHealth: this.engine.playerMaxHealth(),
      activeScene: this.engine.activeScene(),
      cameraX: this.engine.cameraX(),
      cameraY: this.engine.cameraY(),
      cameraZoom: this.engine.cameraZoom(),
      cameraShake: Math.hypot(this.engine.cameraShakeX(), this.engine.cameraShakeY()),
      shooterBullets: this.engine.shooterBullets(),
      shooterWave: this.engine.shooterWave(),
      shooterBossPhase: this.engine.shooterBossPhase(),
      aiCount: this.engine.aiCount(),
      aiX: this.engine.aiX(),
      aiY: this.engine.aiY(),
      bossPhase: this.engine.bossPhase(),
      particleCount: this.engine.particleCount(),
      hitStop: this.engine.hitStopTicks(),
      checkpointSerial: this.engine.checkpointSerial(),
    };
  }

  private clipNameForAsset(assetId: number): string {
    const asset = this.engine.data.assets.find((item) => item.id === assetId);
    if (!asset) return '';
    const file = asset.path.split('/').pop() ?? asset.path;
    const dot = file.lastIndexOf('.');
    return (dot > 0 ? file.slice(0, dot) : file).toLowerCase();
  }

  private syncAudio(): void {
    const audio = this.audio;
    if (!audio || !audio.isUnlocked() || this.disposed) return;
    const sceneIndex = this.engine.activeScene();
    if (sceneIndex !== this.lastAudioScene) {
      const wasFirst = this.lastAudioScene < 0;
      this.lastAudioScene = sceneIndex;
      const scene = this.engine.data.scenes[sceneIndex];
      const clip = scene?.music ? this.clipNameForAsset(scene.music) : '';
      this.lastSceneMusicClip = clip || null;
      const settings = this.engine.data.audio ?? defaultAudioBusSettings();
      if (clip) {
        audio.playMusic(clip, settings.crossfade);
      } else if (!wasFirst) {
        audio.stopMusic(settings.crossfade);
      }
    }
    const serial = this.engine.soundSerial();
    if (serial !== this.lastSoundSerial) {
      this.lastSoundSerial = serial;
      if (serial > 0) {
        const clip = this.engine.lastSound();
        if (clip) {
          if (this.engine.lastSoundKind() === 1) {
            audio.playMusic(clip, this.engine.lastSoundCrossfade());
          } else {
            audio.playSfx(
              clip,
              this.engine.lastSoundVolume(),
              this.engine.lastSoundPan(),
            );
          }
        }
      }
    }
    const stopSerial = this.engine.soundStopSerial();
    if (stopSerial !== this.lastStopSerial) {
      this.lastStopSerial = stopSerial;
      if (stopSerial > 0) audio.stopSfx(this.engine.lastStop());
    }
    const count = this.engine.soundEmitterCount();
    while (this.emitterScratch.length < count) {
      this.emitterScratch.push({ id: 0, clip: '', volume: 0, pan: 0, loop: false });
    }
    this.emitterScratch.length = count;
    for (let i = 0; i < count; i += 1) {
      const slot = this.emitterScratch[i];
      if (!slot) continue;
      slot.id = this.engine.soundEmitterId(i);
      slot.clip = this.engine.soundEmitterClip(i);
      slot.volume = this.engine.soundEmitterVolume(i);
      slot.pan = this.engine.soundEmitterPan(i);
      slot.loop = this.engine.soundEmitterLoop(i);
    }
    audio.syncEmitters(this.emitterScratch);
  }

  stepStill(steps: number): void {
    if (this.disposed) return;
    const count = Math.max(0, Math.min(600, Math.floor(steps)));
    for (let i = 0; i < count; i += 1) {
      this.prev.set(this.current);
      this.engine.setInput(runtimeControlMask(this.keys));
      this.engine.step();
      this.readState(this.current);
      const sceneIndex = this.engine.activeScene();
      if (sceneIndex !== this.lastScene) {
        this.lastScene = sceneIndex;
        this.renderer.setScene(this.engine.data, sceneIndex);
        this.readState(this.current);
        this.prev.set(this.current);
      }
    }
    this.renderStill();
  }

  renderStill(): void {
    if (this.disposed) return;
    const sceneIndex = this.engine.activeScene();
    if (sceneIndex !== this.lastScene) {
      this.lastScene = sceneIndex;
      this.renderer.setScene(this.engine.data, sceneIndex);
    }
    this.readState(this.current);
    this.prev.set(this.current);
    this.lastCoinValue = this.engine.variableCount() > 0 ? this.engine.variableValue(0) : 0;
    this.syncAnimationFrames();
    this.resetCameraInterpolation();
    this.syncCameraToRenderer(0);
    this.syncFrameEffects();
    this.renderer.render(this.prev, this.current, 0, 0);
    this.syncAudio();
    this.onStats(this.collectStats(0, 0, 0));
  }

  variablesJson(): string {
    return this.engine.variablesJson();
  }

  storyJson(): string {
    return this.engine.storyJson();
  }

  storySaveJson(): string {
    return this.engine.storySaveJson();
  }

  storyLoadJson(json: string): boolean {
    const ok = this.engine.storyLoadJson(json);
    if (ok) {
      this.readState(this.current);
      this.prev.set(this.current);
      this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    }
    return ok;
  }

  interact(): boolean {
    const code = this.engine.interact();
    if (code !== 0) this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code !== 0;
  }

  dialogueAdvance(): number {
    const code = this.engine.dialogueAdvance();
    this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code;
  }

  dialogueChoose(choiceIndex: number): number {
    const code = this.engine.dialogueChoose(choiceIndex);
    this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code;
  }

  dialogueClose(): number {
    const code = this.engine.dialogueClose();
    this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code;
  }

  itemUse(index: number): number {
    const code = this.engine.itemUse(index);
    this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code;
  }

  itemEquip(index: number): number {
    const code = this.engine.itemEquip(index);
    this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    return code;
  }

  persistentVariablesJson(): string {
    return this.engine.persistentVariablesJson();
  }

  loadPersistentVariables(json: string): number {
    const count = this.engine.loadPersistentVariables(json);
    if (count > 0) {
      this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    }
    return count;
  }

  startScene(sceneId: number): boolean {
    const code = this.engine.startScene(sceneId);
    if (code !== 0) {
      this.readState(this.current);
      this.prev.set(this.current);
      this.resetCameraInterpolation();
      const sceneIndex = this.engine.activeScene();
      if (sceneIndex !== this.lastScene) {
        this.lastScene = sceneIndex;
        this.renderer.setScene(this.engine.data, sceneIndex);
        this.readState(this.current);
        this.prev.set(this.current);
      }
      this.renderStill();
      this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    }
    return code !== 0;
  }

  exportSave(slot: number, timestampMs: number, thumbnail: string | null, checkpoint = false): string {
    const meta = JSON.stringify({ slot, timestampMs, thumbnail, checkpoint });
    return this.engine.exportSave(meta);
  }

  importSave(json: string): number {
    const code = this.engine.importSave(json);
    if (code !== 0) {
      this.readState(this.current);
      this.prev.set(this.current);
      this.resetCameraInterpolation();
      const sceneIndex = this.engine.activeScene();
      if (sceneIndex !== this.lastScene) {
        this.lastScene = sceneIndex;
        this.renderer.setScene(this.engine.data, sceneIndex);
        this.readState(this.current);
        this.prev.set(this.current);
      }
      this.renderStill();
      this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
    }
    return code;
  }

  captureThumbnail(): string {
    const thumb = document.createElement('canvas');
    thumb.width = 160;
    thumb.height = 90;
    const ctx = thumb.getContext('2d');
    if (!ctx) return '';
    try {
      this.syncAnimationFrames();
      this.syncCameraToRenderer(1);
      this.renderer.render(this.prev, this.current, 1, this.engine.tickCount());
      ctx.imageSmoothingEnabled = true;
      const source = this.canvas;
      const sw = source.width;
      const sh = source.height;
      if (sw <= 0 || sh <= 0) return '';
      const scale = Math.max(160 / sw, 90 / sh);
      const dw = sw * scale;
      const dh = sh * scale;
      ctx.drawImage(source, (160 - dw) / 2, (90 - dh) / 2, dw, dh);
      return thumb.toDataURL('image/png');
    } catch {
      return '';
    }
  }

  scriptEvents(): string {
    return this.engine.scriptEvents();
  }

  scriptActions(actionsJson: string): number {
    return this.engine.scriptActions(actionsJson);
  }

  uiBindings(): string {
    return this.engine.uiBindings();
  }

  uiAction(widgetId: number): number {
    const code = this.engine.uiAction(widgetId);
    if (code === 1 || code === 2 || code === 7) {
      this.readState(this.current);
      this.prev.set(this.current);
      this.resetCameraInterpolation();
      this.lastCoinValue =
        this.engine.variableCount() > 0 ? this.engine.variableValue(0) : 0;
      const sceneIndex = this.engine.activeScene();
      if (sceneIndex !== this.lastScene) {
        this.lastScene = sceneIndex;
        this.renderer.setScene(this.engine.data, sceneIndex);
      }
    }
    return code;
  }

  uiPaused(): boolean {
    return this.engine.uiPaused();
  }

  togglePause(): boolean {
    return this.engine.togglePause();
  }

  setQuality(low: boolean): void {
    this.engine.setQuality(low);
  }

  setFlashLimiter(on: boolean): void {
    this.engine.setFlashLimiter(on);
  }

  start(): void {
    if (this.raf !== 0) return;
    this.lastTime = performance.now();
    this.statsLast = this.lastTime;
    const frame = (now: number): void => {
      if (this.disposed) return;
      const frameStart = performance.now();
      const elapsedMs = Math.min(100, Math.max(0, now - this.lastTime));
      this.lastTime = now;
      this.accumulator += elapsedMs / 1000;
      let steps = 0;
      let stepMsTotal = 0;
      while (this.accumulator >= FIXED_DT && steps < 5) {
        this.prev.set(this.current);
        this.prevCamera = this.readCamera();
        this.engine.setInput(runtimeControlMask(this.keys));
        const started = performance.now();
        this.engine.step();
        stepMsTotal += performance.now() - started;
        this.curCamera = this.readCamera();
        this.readState(this.current);
        this.accumulator -= FIXED_DT;
        steps += 1;
      }
      if (this.accumulator > FIXED_DT * 5) this.accumulator = 0;
      if (steps > 0) this.tickMs = stepMsTotal / steps;
      this.pumpScripts();
      const sceneIndex = this.engine.activeScene();
      if (sceneIndex !== this.lastScene) {
        this.lastScene = sceneIndex;
        this.renderer.setScene(this.engine.data, sceneIndex);
        this.readState(this.current);
        this.prev.set(this.current);
        this.resetCameraInterpolation();
        this.lastCoinValue = this.engine.variableCount() > 0 ? this.engine.variableValue(0) : 0;
      }
      if (steps > 0 && this.engine.variableCount() > 0) {
        const coins = this.engine.variableValue(0);
        this.lastCoinValue = coins;
      }
      const alpha = Math.min(1, Math.max(0, this.accumulator / FIXED_DT));
      this.syncAnimationFrames();
      this.syncCameraToRenderer(alpha);
      this.syncAudio();
      this.syncFrameEffects();
      this.renderer.render(this.prev, this.current, alpha, this.engine.tickCount());

      this.fpsFrames += 1;
      this.fpsElapsed += elapsedMs;
      this.frameWorkTotal += performance.now() - frameStart;
      if (now - this.statsLast >= 250) {
        this.fps = this.fpsElapsed > 0 ? (this.fpsFrames * 1000) / this.fpsElapsed : 0;
        this.frameMs = this.fpsFrames > 0 ? this.frameWorkTotal / this.fpsFrames : 0;
        this.fpsFrames = 0;
        this.fpsElapsed = 0;
        this.frameWorkTotal = 0;
        this.statsLast = now;
        this.onStats(this.collectStats(this.fps, this.frameMs, this.tickMs));
      }
      this.raf = requestAnimationFrame(frame);
    };
    this.raf = requestAnimationFrame(frame);
  }

  stop(): void {
    if (this.raf !== 0) cancelAnimationFrame(this.raf);
    this.raf = 0;
  }

  resize(cssWidth: number, cssHeight: number, dpr: number): void {
    this.renderer.resize(cssWidth, cssHeight, dpr);
  }

  dispose(): void {
    this.disposed = true;
    this.scriptHost?.dispose();
    this.scriptHost = null;
    if (this.raf !== 0) cancelAnimationFrame(this.raf);
    this.raf = 0;
    this.detachInput();
    this.renderer.destroy();
    this.canvas.width = 1;
    this.canvas.height = 1;
  }
}
