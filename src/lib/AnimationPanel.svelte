<script lang="ts">
  import { onDestroy } from 'svelte';
  import Icon from './Icon.svelte';
  import { COPY, type Lang } from './i18n';
  import type {
    AnimationConditionDto,
    AnimationDto,
    AnimStateDto,
    CommandDto,
    ConditionCatalogueEntryDto,
    ProjectDto,
    StateMachineDto,
  } from './bridge';
  import { assetUrl } from './assets';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    selectedEntityId: number | null;
    warnings: string[];
    previewEnabled?: boolean;
    conditions?: ConditionCatalogueEntryDto[];
    onPreview?: (preview: {
      url: string;
      frames: number;
      frame: number;
      prevFrame: number | null;
      onion: boolean;
    } | null) => void;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let {
    lang,
    project,
    selectedEntityId,
    warnings,
    previewEnabled = true,
    conditions = [],
    onPreview,
    onApply,
  }: Props = $props();
  const ui = $derived(COPY[lang].editor.animationUi);
  const animations = $derived(project.animations ?? []);
  const machines = $derived(project.stateMachines ?? []);
  const spriteAssets = $derived(
    project.assets.filter((asset) => asset.kind === 'sprite' || asset.kind === 'tileset'),
  );
  const entities = $derived(project.scenes.flatMap((scene) => scene.entities));

  let selectedAnimId = $state<number | null>(null);
  let selectedMachineId = $state<number | null>(null);
  let previewPos = $state(0);
  let previewPlaying = $state(false);
  let showOnion = $state(true);
  let previewTimer: ReturnType<typeof setInterval> | undefined;

  const selectedAnim = $derived(
    animations.find((item) => item.id === selectedAnimId) ?? animations[0] ?? null,
  );
  const selectedMachine = $derived(
    machines.find((item) => item.id === selectedMachineId) ?? machines[0] ?? null,
  );
  const animAsset = $derived(
    selectedAnim ? (project.assets.find((asset) => asset.id === selectedAnim?.asset) ?? null) : null,
  );
  const sheetFrames = $derived(Math.max(1, animAsset?.frames ?? 1));
  const frameLength = $derived(Math.max(1, selectedAnim?.frames.length ?? 1));
  const previewPosClamped = $derived(Math.min(previewPos, frameLength - 1));
  const currentSheetFrame = $derived(selectedAnim?.frames[previewPosClamped] ?? 0);
  const sheetFrameList = $derived(
    Array.from({ length: Math.min(sheetFrames, 24) }, (_, frame) => ({
      frame,
      order: selectedAnim ? selectedAnim.frames.indexOf(frame) : -1,
    })),
  );

  const fallbackConditions: ConditionCatalogueEntryDto[] = [
    { id: 'grounded', labelFa: 'روی زمین', labelEn: 'Grounded' },
    { id: 'airborne', labelFa: 'توی هوا', labelEn: 'Airborne' },
    { id: 'moving', labelFa: 'در حال دویدن', labelEn: 'Moving' },
    { id: 'idle', labelFa: 'ایستاده', labelEn: 'Idle' },
    { id: 'jumping', labelFa: 'در حال پرش', labelEn: 'Jumping' },
    { id: 'falling', labelFa: 'در حال افتادن', labelEn: 'Falling' },
    { id: 'always', labelFa: 'همیشه', labelEn: 'Always' },
    { id: 'keyDown', labelFa: 'کلید فشار داده شد', labelEn: 'Key pressed' },
    { id: 'onEvent', labelFa: 'رخداد قاب', labelEn: 'Frame event' },
  ];
  // The catalogue comes from Rust (pixia-ir) so state machines and behaviour
  // sentence cards share exactly the same condition ids and fa/en labels.
  const conditionList = $derived(conditions.length > 0 ? conditions : fallbackConditions);
  const conditionLabels = $derived<Record<string, string>>(
    Object.fromEntries(
      conditionList.map((entry) => [entry.id, lang === 'fa' ? entry.labelFa : entry.labelEn]),
    ),
  );
  const conditionTypes = $derived(conditionList.map((entry) => entry.id));

  function localizeWarning(warning: string): string {
    if (lang !== 'fa') return warning;
    const match = warning.match(/state '([^']+)' is unreachable from '([^']+)'/);
    if (match) {
      return `وضعیت «${match[1]}» از حالت شروع «${match[2]}» قابل دسترسی نیست.`;
    }
    return warning;
  }

  function stopPreview(): void {
    if (previewTimer) clearInterval(previewTimer);
    previewTimer = undefined;
    previewPlaying = false;
  }

  function togglePreview(): void {
    if (previewPlaying) {
      stopPreview();
      return;
    }
    if (!selectedAnim || selectedAnim.frames.length <= 1) return;
    previewPlaying = true;
    const fps = Math.max(1, Math.min(24, selectedAnim.fps || 8));
    previewTimer = setInterval(() => {
      previewPos = (previewPos + 1) % Math.max(1, selectedAnim.frames.length);
    }, Math.round(1000 / fps));
  }

  function selectAnimation(id: number): void {
    stopPreview();
    selectedAnimId = id;
    previewPos = 0;
  }

  function selectMachine(id: number): void {
    selectedMachineId = id;
  }

  function cloneAnimation(anim: AnimationDto): AnimationDto {
    return {
      ...anim,
      frames: [...anim.frames],
      events: (anim.events ?? []).map((event) => ({ ...event })),
    };
  }

  async function updateAnimation(
    next: AnimationDto,
    labelFa: string,
    labelEn: string,
  ): Promise<void> {
    await onApply([{ type: 'setAnimation', animation: next }], labelFa, labelEn);
  }

  async function createAnimation(): Promise<void> {
    if (spriteAssets.length === 0) return;
    const selected = selectedEntityId
      ? entities.find((entity) => entity.id === selectedEntityId)
      : undefined;
    const sprite = selected?.components.find((component) => component.type === 'sprite');
    const selectedAsset =
      sprite && sprite.type === 'sprite' && sprite.asset !== null
        ? spriteAssets.find((asset) => asset.id === sprite.asset)
        : undefined;
    const asset = selectedAsset ?? spriteAssets[0];
    if (!asset) return;
    const id = project.nextId;
    const frameCount = Math.max(1, asset.frames ?? 1);
    const animation: AnimationDto = {
      id,
      name: lang === 'fa' ? `انیمیشن ${animations.length + 1}` : `Animation ${animations.length + 1}`,
      asset: asset.id,
      frames: frameCount > 1 ? [0, 1] : [0],
      fps: 8,
      loopMode: 'loop',
      blend: 'snap',
      events: [],
    };
    await onApply(
      [{ type: 'addAnimation', animation }],
      `ساختن انیمیشن «${animation.name}»`,
      `Create animation "${animation.name}"`,
    );
    selectedAnimId = id;
    previewPos = 0;
  }

  async function deleteAnimation(anim: AnimationDto): Promise<void> {
    stopPreview();
    await onApply(
      [
        {
          type: 'removeAnimation',
          animation: cloneAnimation(anim),
          restoreNextId: project.nextId,
        },
      ],
      `برداشتن انیمیشن «${anim.name}»`,
      `Remove animation "${anim.name}"`,
    );
  }

  function toggleFrame(frame: number): void {
    if (!selectedAnim) return;
    const next = cloneAnimation(selectedAnim);
    const index = next.frames.indexOf(frame);
    if (index >= 0) {
      if (next.frames.length <= 1) return;
      next.frames.splice(index, 1);
      next.events = (next.events ?? [])
        .filter((event) => event.frame < next.frames.length)
        .map((event) => ({
          ...event,
          frame: event.frame > index ? event.frame - 1 : event.frame,
        }));
    } else {
      next.frames.push(frame);
    }
    void updateAnimation(
      next,
      `ویرایش قاب‌های «${next.name}»`,
      `Edit frames of "${next.name}"`,
    );
  }

  function setFps(anim: AnimationDto, fps: number): void {
    const next = cloneAnimation(anim);
    next.fps = Math.max(1, Math.min(60, Math.round(fps)));
    void updateAnimation(next, `تغییر سرعت «${next.name}»`, `Change speed of "${next.name}"`);
  }

  function setLoopMode(anim: AnimationDto, loopMode: AnimationDto['loopMode']): void {
    const next = cloneAnimation(anim);
    next.loopMode = loopMode;
    void updateAnimation(next, `تغییر تکرار «${next.name}»`, `Change loop of "${next.name}"`);
  }

  function setBlend(anim: AnimationDto, blend: NonNullable<AnimationDto['blend']>): void {
    const next = cloneAnimation(anim);
    next.blend = blend;
    void updateAnimation(next, `تغییر ترکیب قاب‌های «${next.name}»`, `Change frame blend of "${next.name}"`);
  }

  function renameAnimation(anim: AnimationDto, name: string): void {
    const trimmed = name.trim();
    if (!trimmed || trimmed === anim.name) return;
    const next = cloneAnimation(anim);
    next.name = trimmed;
    void updateAnimation(next, `تغییر نام انیمیشن`, `Rename animation`);
  }

  function addEvent(anim: AnimationDto): void {
    const next = cloneAnimation(anim);
    next.events = [...(next.events ?? []), { frame: 0, kind: 'footstep' }];
    void updateAnimation(next, `افزودن رخداد قاب`, `Add frame event`);
  }

  function updateEvent(
    anim: AnimationDto,
    index: number,
    patch: { frame?: number; kind?: string },
  ): void {
    const next = cloneAnimation(anim);
    const events = [...(next.events ?? [])];
    const current = events[index];
    if (!current) return;
    events[index] = { ...current, ...patch };
    next.events = events;
    void updateAnimation(next, `ویرایش رخداد قاب`, `Edit frame event`);
  }

  function removeEvent(anim: AnimationDto, index: number): void {
    const next = cloneAnimation(anim);
    next.events = (next.events ?? []).filter((_, i) => i !== index);
    void updateAnimation(next, `برداشتن رخداد قاب`, `Remove frame event`);
  }

  function cloneMachine(machine: StateMachineDto): StateMachineDto {
    return {
      ...machine,
      states: machine.states.map((state) => ({
        ...state,
        transitions: state.transitions.map((transition) => ({
          ...transition,
          condition: { ...transition.condition },
        })),
      })),
    };
  }

  async function updateMachine(
    next: StateMachineDto,
    labelFa: string,
    labelEn: string,
  ): Promise<void> {
    await onApply([{ type: 'setStateMachine', machine: next }], labelFa, labelEn);
  }

  async function createMachine(): Promise<void> {
    const firstAnim = animations[0];
    if (!firstAnim) return;
    const id = project.nextId;
    let initial = 'idle';
    const taken = new Set<string>();
    const machine: StateMachineDto = {
      id,
      name: lang === 'fa' ? `ماشین ${machines.length + 1}` : `Machine ${machines.length + 1}`,
      owner: selectedEntityId,
      initial,
      states: [
        {
          name: initial,
          animation: firstAnim.id,
          transitions: [],
        },
      ],
    };
    void taken;
    void initial;
    await onApply(
      [{ type: 'addStateMachine', machine }],
      `ساختن ماشین حالت «${machine.name}»`,
      `Create state machine "${machine.name}"`,
    );
    selectedMachineId = id;
  }

  async function deleteMachine(machine: StateMachineDto): Promise<void> {
    await onApply(
      [
        {
          type: 'removeStateMachine',
          machine: cloneMachine(machine),
          restoreNextId: project.nextId,
        },
      ],
      `برداشتن ماشین حالت «${machine.name}»`,
      `Remove state machine "${machine.name}"`,
    );
  }

  function addState(machine: StateMachineDto): void {
    const firstAnim = animations[0];
    if (!firstAnim) return;
    const next = cloneMachine(machine);
    let index = next.states.length + 1;
    let name = `state ${index}`;
    const names = new Set(next.states.map((state) => state.name));
    while (names.has(name)) {
      index += 1;
      name = `state ${index}`;
    }
    next.states = [
      ...next.states,
      { name, animation: firstAnim.id, transitions: [] },
    ];
    void updateMachine(next, `افزودن حالت «${name}»`, `Add state "${name}"`);
  }

  function removeState(machine: StateMachineDto, stateName: string): void {
    if (machine.states.length <= 1) return;
    const next = cloneMachine(machine);
    next.states = next.states
      .filter((state) => state.name !== stateName)
      .map((state) => ({
        ...state,
        transitions: state.transitions.filter((transition) => transition.to !== stateName),
      }));
    if (next.initial === stateName) {
      next.initial = next.states[0]?.name ?? '';
    }
    void updateMachine(next, `برداشتن حالت «${stateName}»`, `Remove state "${stateName}"`);
  }

  function updateState(
    machine: StateMachineDto,
    index: number,
    patch: Partial<Pick<AnimStateDto, 'name' | 'animation'>>,
  ): void {
    const next = cloneMachine(machine);
    const state = next.states[index];
    if (!state) return;
    const previousName = state.name;
    if (patch.name !== undefined) {
      const trimmed = patch.name.trim();
      if (!trimmed || trimmed === state.name) return;
      if (next.states.some((other, i) => i !== index && other.name === trimmed)) return;
      state.name = trimmed;
      for (const item of next.states) {
        item.transitions = item.transitions.map((transition) => ({
          ...transition,
          to: transition.to === previousName ? trimmed : transition.to,
        }));
      }
      if (next.initial === previousName) next.initial = trimmed;
    }
    if (patch.animation !== undefined) state.animation = patch.animation;
    void updateMachine(next, `ویرایش ماشین حالت «${next.name}»`, `Edit state machine "${next.name}"`);
  }

  function setInitial(machine: StateMachineDto, stateName: string): void {
    if (machine.initial === stateName) return;
    const next = cloneMachine(machine);
    next.initial = stateName;
    void updateMachine(next, `تغییر حالت شروع`, `Set initial state`);
  }

  function setOwner(machine: StateMachineDto, value: string): void {
    const next = cloneMachine(machine);
    next.owner = value === '' ? null : Number(value);
    void updateMachine(next, `تغییر صاحب ماشین حالت`, `Set state machine owner`);
  }

  function addTransition(machine: StateMachineDto, stateIndex: number): void {
    const next = cloneMachine(machine);
    const state = next.states[stateIndex];
    if (!state) return;
    const target =
      next.states.find((item) => item.name !== state.name)?.name ?? state.name;
    state.transitions = [
      ...state.transitions,
      { to: target, condition: { type: 'jumping' } },
    ];
    void updateMachine(next, `افزودن گذار`, `Add transition`);
  }

  function updateTransition(
    machine: StateMachineDto,
    stateIndex: number,
    transitionIndex: number,
    patch: { to?: string; condition?: AnimationConditionDto },
  ): void {
    const next = cloneMachine(machine);
    const state = next.states[stateIndex];
    const transition = state?.transitions[transitionIndex];
    if (!state || !transition) return;
    if (patch.to !== undefined) transition.to = patch.to;
    if (patch.condition !== undefined) transition.condition = patch.condition;
    void updateMachine(next, `ویرایش گذار`, `Edit transition`);
  }

  function removeTransition(
    machine: StateMachineDto,
    stateIndex: number,
    transitionIndex: number,
  ): void {
    const next = cloneMachine(machine);
    const state = next.states[stateIndex];
    if (!state) return;
    state.transitions = state.transitions.filter((_, i) => i !== transitionIndex);
    void updateMachine(next, `برداشتن گذار`, `Remove transition`);
  }

  function conditionParam(condition: AnimationConditionDto): string {
    if (condition.type === 'keyDown') return condition.action;
    if (condition.type === 'onEvent') return condition.tag;
    return '';
  }

  function setCondition(
    machine: StateMachineDto,
    stateIndex: number,
    transitionIndex: number,
    type: string,
  ): void {
    const condition: AnimationConditionDto =
      type === 'keyDown'
        ? { type: 'keyDown', action: 'jump' }
        : type === 'onEvent'
          ? { type: 'onEvent', tag: 'footstep' }
          : ({ type } as AnimationConditionDto);
    updateTransition(machine, stateIndex, transitionIndex, { condition });
  }

  $effect(() => {
    void selectedEntityId;
    if (!onPreview) return;
    if (!previewEnabled || !selectedAnim || !animAsset) {
      onPreview(null);
      return;
    }
    const url = assetUrl(animAsset.path);
    if (!url) {
      onPreview(null);
      return;
    }
    const index = Math.min(previewPos, selectedAnim.frames.length - 1);
    const frame = selectedAnim.frames[index] ?? 0;
    const prevIndex =
      index > 0
        ? index - 1
        : selectedAnim.loopMode === 'loop' && selectedAnim.frames.length > 1
          ? selectedAnim.frames.length - 1
          : -1;
    const prevFrame = prevIndex >= 0 ? (selectedAnim.frames[prevIndex] ?? null) : null;
    onPreview({
      url,
      frames: sheetFrames,
      frame,
      prevFrame,
      onion: showOnion && prevFrame !== null,
    });
  });

  onDestroy(() => {
    stopPreview();
    onPreview?.(null);
  });
</script>

<div class="anim-panel" data-testid="animation-panel">
  <section class="anim-section">
    <div class="section-head">
      <h3>{ui.animations}</h3>
      <button
        type="button"
        class="small-btn primary"
        data-testid="anim-new"
        disabled={spriteAssets.length === 0}
        onclick={() => void createAnimation()}
      >
        <Icon name="plus" size={13} />
        <span>{ui.newAnimation}</span>
      </button>
    </div>
    <div class="anim-list" data-testid="anim-list">
      {#each animations as anim (anim.id)}
        <button
          type="button"
          class="anim-chip animation-chip {selectedAnim?.id === anim.id ? 'active' : ''}"
          data-testid="anim-chip-{anim.id}"
          onclick={() => selectAnimation(anim.id)}
        >
          {anim.name}
        </button>
      {/each}
    </div>
    {#if selectedAnim}
      <div class="anim-editor" data-testid="anim-editor">
        <div class="field-row">
          <label class="field">
            <span>{ui.name}</span>
            <input
              type="text"
              value={selectedAnim.name}
              data-testid="anim-name"
              onchange={(event) => renameAnimation(selectedAnim, event.currentTarget.value)}
            />
          </label>
          <button
            type="button"
            class="small-btn danger"
            data-testid="anim-delete"
            onclick={() => void deleteAnimation(selectedAnim)}
          >
            {ui.delete}
          </button>
        </div>
        <div class="preview-row">
          <div class="preview-box" dir="ltr">
            {#if animAsset && assetUrl(animAsset.path)}
              <div class="preview-clip" style="width: 64px; height: 64px">
                {#key currentSheetFrame}
                  <img
                    class="preview-frame {selectedAnim.blend === 'crossfade' ? 'fade-in' : ''}"
                    src={assetUrl(animAsset.path)}
                    alt=""
                    data-blend={selectedAnim.blend ?? 'snap'}
                    style="width: {64 * sheetFrames}px; transform: translateX(-{currentSheetFrame * 64}px)"
                  />
                {/key}
              </div>
            {/if}
          </div>
          <div class="preview-meta">
            <span dir="ltr" data-testid="anim-preview-frame" data-frame={previewPosClamped}>
              {previewPosClamped + 1} / {selectedAnim.frames.length}
            </span>
            <button
              type="button"
              class="small-btn"
              data-testid="anim-play"
              disabled={selectedAnim.frames.length <= 1}
              onclick={togglePreview}
            >
              <Icon name={previewPlaying ? 'stop' : 'play'} size={12} />
              <span>{previewPlaying ? ui.pause : ui.play}</span>
            </button>
            <span class="muted" dir="ltr" data-testid="anim-preview-time">
              {(selectedAnim.frames.length / Math.max(1, selectedAnim.fps)).toFixed(2)}s
            </span>
            <button
              type="button"
              class="small-btn onion-btn {showOnion ? 'active' : ''}"
              data-testid="anim-onion"
              aria-pressed={showOnion}
              onclick={() => (showOnion = !showOnion)}
            >
              <Icon name="onion" size={12} />
              <span>{ui.onion}</span>
            </button>
          </div>
        </div>
        <label class="field">
          <span>{ui.asset}</span>
          <select
            value={selectedAnim.asset}
            data-testid="anim-asset"
            onchange={(event) => {
              const next = cloneAnimation(selectedAnim);
              next.asset = Number(event.currentTarget.value);
              next.frames = [0];
              next.events = [];
              void updateAnimation(next, 'تغییر تصویر انیمیشن', 'Change animation asset');
            }}
          >
            {#each spriteAssets as asset (asset.id)}
              <option value={asset.id}>{asset.name}</option>
            {/each}
          </select>
        </label>
        <p class="hint">{ui.toggleFrameHint}</p>
        <div class="sheet-frames" data-testid="anim-sheet-frames">
          {#each sheetFrameList as item (item.frame)}
            <button
              type="button"
              class="sheet-frame {item.order >= 0 ? 'included' : ''}"
              data-testid="anim-frame-toggle-{item.frame}"
              aria-pressed={item.order >= 0}
              title="frame {item.frame + 1}"
              onclick={() => toggleFrame(item.frame)}
            >
              {#if animAsset && assetUrl(animAsset.path)}
                <div class="clip" dir="ltr">
                  <img
                    src={assetUrl(animAsset.path)}
                    alt=""
                    style="width: {30 * sheetFrames}px; transform: translateX(-{item.frame * 30}px)"
                  />
                </div>
              {/if}
              {#if item.order >= 0}
                <span class="order">{item.order + 1}</span>
              {/if}
            </button>
          {/each}
        </div>
        <div class="field-row">
          <label class="field">
            <span>{ui.fps} <b dir="ltr">{selectedAnim.fps}</b></span>
            <input
              type="range"
              min="1"
              max="24"
              value={selectedAnim.fps}
              data-testid="anim-fps"
              onchange={(event) => setFps(selectedAnim, Number(event.currentTarget.value))}
            />
          </label>
          <label class="field">
            <span>{ui.loopMode}</span>
            <select
              value={selectedAnim.loopMode}
              data-testid="anim-loop"
              onchange={(event) =>
                setLoopMode(selectedAnim, event.currentTarget.value as AnimationDto['loopMode'])}
            >
              <option value="loop">{ui.loop}</option>
              <option value="once">{ui.once}</option>
              <option value="pingPong">{ui.pingPong}</option>
            </select>
          </label>
        </div>
        <div class="field-row">
          <label class="field">
            <span>{ui.blend}</span>
            <select
              value={selectedAnim.blend ?? 'snap'}
              data-testid="anim-blend"
              onchange={(event) =>
                setBlend(
                  selectedAnim,
                  event.currentTarget.value as NonNullable<AnimationDto['blend']>,
                )}
            >
              <option value="snap">{ui.snap}</option>
              <option value="crossfade">{ui.crossfade}</option>
            </select>
          </label>
        </div>
        <div class="events-head">
          <span>{ui.events}</span>
          <button
            type="button"
            class="small-btn"
            data-testid="anim-add-event"
            onclick={() => addEvent(selectedAnim)}
          >
            {ui.addEvent}
          </button>
        </div>
        {#each selectedAnim.events ?? [] as event, index (index)}
          <div class="event-row" data-testid="anim-event-row">
            <label class="mini-field">
              <span>{ui.eventFrame}</span>
              <select
                value={event.frame}
                onchange={(e) =>
                  updateEvent(selectedAnim, index, { frame: Number(e.currentTarget.value) })}
              >
                {#each Array.from({ length: selectedAnim.frames.length }, (_, i) => i) as pos (pos)}
                  <option value={pos}>{pos + 1}</option>
                {/each}
              </select>
            </label>
            <label class="mini-field grow">
              <span>{ui.eventKind}</span>
              <input
                type="text"
                value={event.kind}
                data-testid="anim-event-kind"
                onchange={(e) =>
                  updateEvent(selectedAnim, index, { kind: e.currentTarget.value.trim() || 'event' })}
              />
            </label>
            <button
              type="button"
              class="small-btn danger"
              data-testid="anim-event-remove"
              onclick={() => removeEvent(selectedAnim, index)}
            >
              {ui.remove}
            </button>
          </div>
        {/each}
      </div>
    {:else}
      <p class="hint">{ui.needAnimation}</p>
    {/if}
  </section>

  <section class="anim-section">
    <div class="section-head">
      <h3>{ui.stateMachines}</h3>
      <button
        type="button"
        class="small-btn primary"
        data-testid="machine-new"
        disabled={animations.length === 0}
        onclick={() => void createMachine()}
      >
        <Icon name="plus" size={13} />
        <span>{ui.newMachine}</span>
      </button>
    </div>
    <div class="anim-list" data-testid="machine-list">
      {#each machines as machine (machine.id)}
        <button
          type="button"
          class="anim-chip machine-chip {selectedMachine?.id === machine.id ? 'active' : ''}"
          data-testid="machine-chip-{machine.id}"
          onclick={() => selectMachine(machine.id)}
        >
          {machine.name}
        </button>
      {/each}
    </div>
    {#if selectedMachine}
      <div class="machine-editor" data-testid="machine-editor">
        <div class="field-row">
          <label class="field">
            <span>{ui.ownerPlayer}</span>
            <select
              value={selectedMachine.owner ?? ''}
              data-testid="machine-owner"
              onchange={(event) => setOwner(selectedMachine, event.currentTarget.value)}
            >
              <option value="">{ui.ownerPlayer}</option>
              {#each entities as entity (entity.id)}
                <option value={entity.id}>{entity.name}</option>
              {/each}
            </select>
          </label>
          <button
            type="button"
            class="small-btn danger"
            data-testid="machine-delete"
            onclick={() => void deleteMachine(selectedMachine)}
          >
            {ui.delete}
          </button>
        </div>
        <div class="field-row">
          <label class="field">
            <span>{ui.initial}</span>
            <select
              value={selectedMachine.initial}
              data-testid="machine-initial"
              onchange={(event) => setInitial(selectedMachine, event.currentTarget.value)}
            >
              {#each selectedMachine.states as state (state.name)}
                <option value={state.name}>{state.name}</option>
              {/each}
            </select>
          </label>
          <button
            type="button"
            class="small-btn"
            data-testid="machine-add-state"
            onclick={() => addState(selectedMachine)}
          >
            {ui.addState}
          </button>
        </div>
        {#each selectedMachine.states as state, stateIndex (state.name)}
          <article class="state-card" data-testid="state-card-{state.name}">
            <div class="field-row">
              <label class="field grow">
                <span>{ui.stateName}</span>
                <input
                  type="text"
                  value={state.name}
                  data-testid="state-name-{stateIndex}"
                  onchange={(e) => updateState(selectedMachine, stateIndex, { name: e.currentTarget.value })}
                />
              </label>
              {#if selectedMachine.initial === state.name}
                <span class="initial-badge">{ui.initial}</span>
              {:else}
                <button
                  type="button"
                  class="small-btn"
                  data-testid="state-initial-{stateIndex}"
                  onclick={() => setInitial(selectedMachine, state.name)}
                >
                  ★
                </button>
              {/if}
              <button
                type="button"
                class="small-btn danger"
                data-testid="state-remove-{stateIndex}"
                disabled={selectedMachine.states.length <= 1}
                onclick={() => removeState(selectedMachine, state.name)}
              >
                {ui.remove}
              </button>
            </div>
            <label class="field">
              <span>{ui.stateAnimation}</span>
              <select
                value={state.animation}
                data-testid="state-animation-{stateIndex}"
                onchange={(e) =>
                  updateState(selectedMachine, stateIndex, { animation: Number(e.currentTarget.value) })}
              >
                {#each animations as anim (anim.id)}
                  <option value={anim.id}>{anim.name}</option>
                {/each}
              </select>
            </label>
            <div class="transitions-head">
              <span>{ui.transitions}</span>
              <button
                type="button"
                class="small-btn"
                data-testid="state-add-transition-{stateIndex}"
                onclick={() => addTransition(selectedMachine, stateIndex)}
              >
                {ui.addTransition}
              </button>
            </div>
            {#each state.transitions as transition, transitionIndex (transitionIndex)}
              <div class="transition-row" data-testid="transition-row">
                <label class="mini-field">
                  <span>{ui.when}</span>
                  <select
                    value={transition.condition.type}
                    data-testid="transition-cond-type"
                    onchange={(e) =>
                      setCondition(
                        selectedMachine,
                        stateIndex,
                        transitionIndex,
                        e.currentTarget.value,
                      )}
                  >
                    {#each conditionTypes as type (type)}
                      <option value={type}>{conditionLabels[type]}</option>
                    {/each}
                  </select>
                </label>
                {#if transition.condition.type === 'keyDown' || transition.condition.type === 'onEvent'}
                  <label class="mini-field">
                    <span>
                      {transition.condition.type === 'keyDown' ? ui.keyAction : ui.eventTag}
                    </span>
                    <input
                      type="text"
                      value={conditionParam(transition.condition)}
                      data-testid="transition-param"
                      onchange={(e) => {
                        const value = e.currentTarget.value.trim() || 'jump';
                        const condition: AnimationConditionDto =
                          transition.condition.type === 'keyDown'
                            ? { type: 'keyDown', action: value }
                            : { type: 'onEvent', tag: value };
                        updateTransition(selectedMachine, stateIndex, transitionIndex, {
                          condition,
                        });
                      }}
                    />
                  </label>
                {/if}
                <label class="mini-field">
                  <span>{ui.toState}</span>
                  <select
                    value={transition.to}
                    data-testid="transition-to"
                    onchange={(e) =>
                      updateTransition(selectedMachine, stateIndex, transitionIndex, {
                        to: e.currentTarget.value,
                      })}
                  >
                    {#each selectedMachine.states as target (target.name)}
                      <option value={target.name}>{target.name}</option>
                    {/each}
                  </select>
                </label>
                <button
                  type="button"
                  class="small-btn danger"
                  data-testid="transition-remove"
                  onclick={() => removeTransition(selectedMachine, stateIndex, transitionIndex)}
                >
                  ×
                </button>
              </div>
            {/each}
          </article>
        {/each}
      </div>
    {/if}
  </section>

  {#if warnings.length > 0}
    <section class="anim-section warnings" data-testid="anim-warnings" role="status">
      <strong>{ui.warnings}</strong>
      <ul>
        {#each warnings as warning}
          <li>{localizeWarning(warning)}</li>
        {/each}
      </ul>
    </section>
  {/if}
</div>

<style>
  .anim-panel {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .anim-section {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .section-head h3 {
    margin: 0;
    font-size: 12.5px;
    font-weight: 700;
  }
  .small-btn {
    min-height: 26px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 0 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 10px;
    cursor: pointer;
  }
  .small-btn.primary {
    border-color: transparent;
    background: linear-gradient(180deg, #ffc24d, #ffb020);
    color: #1b1200;
    font-weight: 700;
  }
  .small-btn.danger {
    border-color: rgb(255 107 107 / 0.4);
    color: var(--danger, #ff6b6b);
  }
  .small-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .anim-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .anim-chip {
    min-height: 24px;
    padding: 0 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
  }
  .anim-chip.active {
    border-color: transparent;
    background: rgb(98 177 255 / 0.22);
    color: #bfe0ff;
    font-weight: 700;
  }
  .anim-editor,
  .machine-editor {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .field-row {
    display: flex;
    align-items: flex-end;
    gap: 6px;
  }
  .field {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 10px;
    color: var(--muted);
  }
  .field.grow {
    flex: 1;
  }
  .field input,
  .field select,
  .mini-field input,
  .mini-field select {
    width: 100%;
    min-height: 28px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 11px;
    padding: 0 6px;
  }
  .hint {
    margin: 0;
    font-size: 10px;
    line-height: 1.6;
    color: var(--muted);
  }
  .preview-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .preview-box {
    width: 68px;
    height: 68px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 10px;
    border: 1px solid var(--border);
    background:
      repeating-conic-gradient(rgb(255 255 255 / 0.05) 0% 25%, transparent 0% 50%) 50% / 12px 12px,
      var(--bg);
  }
  .preview-clip,
  .clip {
    overflow: hidden;
    image-rendering: pixelated;
  }
  .preview-clip img,
  .clip img {
    display: block;
    image-rendering: pixelated;
  }
  .preview-frame.fade-in {
    animation: frame-crossfade 140ms ease-out;
  }
  @keyframes frame-crossfade {
    from {
      opacity: 0.35;
    }
    to {
      opacity: 1;
    }
  }
  .onion-btn.active {
    border-color: rgb(255 176 32 / 0.55);
    color: #ffd28a;
    background: rgb(255 176 32 / 0.12);
  }
  @media (prefers-reduced-motion: reduce) {
    .preview-frame.fade-in {
      animation: none;
    }
  }
  .preview-meta {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    font-size: 10.5px;
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
    font-size: 10px;
  }
  .sheet-frames {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(34px, 1fr));
    gap: 4px;
  }
  .sheet-frame {
    position: relative;
    height: 34px;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg);
    overflow: hidden;
    cursor: pointer;
  }
  .sheet-frame.included {
    border-color: #62b1ff;
    background: rgb(98 177 255 / 0.14);
  }
  .sheet-frame .clip {
    width: 30px;
    height: 30px;
  }
  .sheet-frame .order {
    position: absolute;
    inset-inline-end: 1px;
    bottom: 1px;
    min-width: 13px;
    height: 13px;
    padding: 0 3px;
    border-radius: 999px;
    background: #3f93f2;
    color: #081221;
    font-size: 8.5px;
    font-weight: 700;
    display: grid;
    place-items: center;
  }
  .events-head,
  .transitions-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--muted);
    margin-top: 2px;
  }
  .event-row,
  .transition-row {
    display: flex;
    align-items: flex-end;
    gap: 4px;
    flex-wrap: wrap;
  }
  .mini-field {
    flex: 1;
    min-width: 54px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 9px;
    color: var(--muted);
  }
  .mini-field.grow {
    flex: 1.4;
  }
  .state-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(255 255 255 / 0.02);
  }
  .initial-badge {
    padding: 3px 7px;
    border-radius: 999px;
    background: rgb(255 176 32 / 0.18);
    color: #ffd28a;
    font-size: 9px;
    white-space: nowrap;
  }
  .warnings {
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid rgb(255 176 32 / 0.4);
    background: rgb(255 176 32 / 0.08);
    font-size: 10.5px;
    color: #ffd28a;
  }
  .warnings ul {
    margin: 4px 0 0;
    padding-inline-start: 16px;
  }
</style>
