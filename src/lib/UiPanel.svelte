<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import type {
    CommandDto,
    IdDto,
    ProjectDto,
    UiActionDto,
    UiAnchorDto,
    UiBindingDto,
    UiScreenDto,
    UiStyleDto,
    UiWidgetDto,
    UiWidgetKindDto,
  } from './bridge';
  import { assetUrl } from './assets';
  import Icon from './Icon.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    activeSceneId: number | null;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, activeSceneId, onApply }: Props = $props();
  const t = $derived(COPY[lang].editor);
  const u = $derived(t.uiUi);
  const screens = $derived(project.uiScreens ?? []);
  let activeScreenIndex = $state(0);
  let selectedWidgetId = $state<number | null>(null);
  let framePreset = $state<'pc' | 'phone' | 'phoneLandscape'>('pc');
  let drag = $state<{ id: number; startX: number; startY: number; dx: number; dy: number } | null>(null);
  let stageEl = $state<HTMLDivElement | null>(null);

  const activeScreen = $derived<UiScreenDto | null>(
    screens[Math.min(activeScreenIndex, Math.max(0, screens.length - 1))] ?? null,
  );
  const selectedWidget = $derived<UiWidgetDto | null>(
    activeScreen && selectedWidgetId !== null
      ? (activeScreen.widgets.find((widget) => widget.id === selectedWidgetId) ?? null)
      : null,
  );
  const spriteAssets = $derived(project.assets.filter((asset) => asset.kind === 'sprite'));
  const numericVariables = $derived(project.variables.length > 0 ? project.variables : []);

  $effect(() => {
    if (screens.length === 0) activeScreenIndex = 0;
    else if (activeScreenIndex >= screens.length) activeScreenIndex = screens.length - 1;
    if (activeScreen && selectedWidgetId !== null) {
      if (!activeScreen.widgets.some((widget) => widget.id === selectedWidgetId)) {
        selectedWidgetId = null;
      }
    }
  });

  const ANCHORS: readonly UiAnchorDto[] = [
    'topLeft',
    'topCenter',
    'topRight',
    'middleLeft',
    'center',
    'middleRight',
    'bottomLeft',
    'bottomCenter',
    'bottomRight',
  ];
  const KINDS: readonly UiWidgetKindDto[] = ['text', 'button', 'bar', 'image', 'joystick'];
  const STYLES: readonly UiStyleDto[] = ['primary', 'secondary', 'ghost', 'danger'];
  const ACTIONS: readonly UiActionDto['type'][] = [
    'none',
    'startGame',
    'pause',
    'resume',
    'restart',
    'win',
    'changeScene',
    'openScreen',
    'closeScreen',
    'toggleLanguage',
    'volumeUp',
    'volumeDown',
    'undo',
    'nextLevel',
    'startScene',
  ];
  const SCREEN_KINDS = ['hud', 'mainMenu', 'pause', 'win', 'lose', 'settings'] as const;
  const KIND_ICON: Record<UiWidgetKindDto, 'behaviour' | 'play' | 'reset' | 'assets' | 'ui'> = {
    text: 'behaviour',
    button: 'play',
    bar: 'reset',
    image: 'assets',
    joystick: 'ui',
  };
  const ACTION_LABEL: Record<UiActionDto['type'], string> = $derived({
    none: u.actionNone,
    startGame: u.actionStartGame,
    pause: u.actionPause,
    resume: u.actionResume,
    restart: u.actionRestart,
    win: u.actionWin,
    changeScene: u.actionChangeScene,
    openScreen: u.actionOpenScreen,
    closeScreen: u.actionCloseScreen,
    toggleLanguage: u.actionToggleLanguage,
    volumeUp: u.actionVolumeUp,
    volumeDown: u.actionVolumeDown,
    undo: u.actionUndo,
    nextLevel: u.actionNextLevel,
    startScene: u.actionStartScene,
  });

  function screenLabelFa(kind: string): string {
    return COPY.fa.editor.uiUi.screenKinds[kind as keyof typeof COPY.fa.editor.uiUi.screenKinds] ?? kind;
  }
  function screenLabelEn(kind: string): string {
    return COPY.en.editor.uiUi.screenKinds[kind as keyof typeof COPY.en.editor.uiUi.screenKinds] ?? kind;
  }

  async function commitScreen(next: UiScreenDto, labelFa: string, labelEn: string): Promise<void> {
    await onApply([{ type: 'setUiScreen', screen: next }], labelFa, labelEn);
  }

  async function addScreen(): Promise<void> {
    const id = project.nextId;
    const screen: UiScreenDto = {
      id,
      name: `Screen ${screens.length + 1}`,
      kind: 'hud',
      widgets: [],
    };
    await onApply([{ type: 'addUiScreen', screen }], 'ساختن صفحهٔ تازه', 'Create new screen');
    activeScreenIndex = Math.max(0, screens.length);
    selectedWidgetId = null;
  }

  async function removeScreen(): Promise<void> {
    if (!activeScreen) return;
    await onApply(
      [{ type: 'removeUiScreen', screen: activeScreen }],
      `برداشتن صفحهٔ «${activeScreen.name}»`,
      `Remove screen "${activeScreen.name}"`,
    );
    activeScreenIndex = 0;
    selectedWidgetId = null;
  }

  function patchScreen(patch: Partial<UiScreenDto>): void {
    if (!activeScreen) return;
    const next: UiScreenDto = { ...activeScreen, ...patch };
    void commitScreen(next, `ویرایش صفحهٔ «${next.name}»`, `Edit screen "${next.name}"`);
  }

  async function addWidget(kind: UiWidgetKindDto): Promise<void> {
    if (!activeScreen) return;
    const id = project.nextId;
    const count = activeScreen.widgets.length;
    const base: UiWidgetDto = {
      id,
      name: `${kind}-${count + 1}`,
      kind,
      x: 120 + (count % 4) * 60,
      y: 120 + (count % 3) * 50,
      width: kind === 'button' ? 220 : kind === 'bar' ? 200 : kind === 'joystick' ? 120 : 240,
      height: kind === 'button' ? 52 : kind === 'bar' ? 24 : kind === 'joystick' ? 120 : 40,
      anchor: 'topLeft',
      text: kind === 'joystick' ? '' : `${u.kinds[kind]} ${count + 1}`,
      textEn: kind === 'joystick' ? undefined : `${u.kinds[kind]} ${count + 1}`,
      action: kind === 'button' ? { type: 'startGame' } : { type: 'none' },
      style: kind === 'button' ? 'primary' : 'secondary',
      fontSize: kind === 'text' ? 24 : 16,
      visible: true,
    };
    if (kind === 'bar') {
      base.binding = { type: 'hearts' };
      base.maxValue = 3;
    }
    if (kind === 'image') {
      base.image = spriteAssets[0]?.id;
    }
    const next: UiScreenDto = { ...activeScreen, widgets: [...activeScreen.widgets, base] };
    await commitScreen(next, `افزودن ${u.kinds[kind]}`, `Add ${u.kinds[kind]}`);
    selectedWidgetId = id;
  }

  function patchWidget(patch: Partial<UiWidgetDto>): void {
    if (!activeScreen || !selectedWidget) return;
    const nextWidget: UiWidgetDto = { ...selectedWidget, ...patch };
    const next: UiScreenDto = {
      ...activeScreen,
      widgets: activeScreen.widgets.map((widget) =>
        widget.id === selectedWidget.id ? nextWidget : widget,
      ),
    };
    void commitScreen(
      next,
      `ویرایش ویجت «${nextWidget.name}»`,
      `Edit widget "${nextWidget.name}"`,
    );
  }

  function deleteWidget(): void {
    if (!activeScreen || !selectedWidget) return;
    const next: UiScreenDto = {
      ...activeScreen,
      widgets: activeScreen.widgets.filter((widget) => widget.id !== selectedWidget.id),
    };
    selectedWidgetId = null;
    void commitScreen(next, 'برداشتن ویجت', 'Remove widget');
  }

  function num(event: Event): number {
    return Number((event.currentTarget as HTMLInputElement | HTMLSelectElement).value);
  }

  function bindingType(binding: UiBindingDto | undefined): 'none' | 'variable' | 'hearts' | 'timer' {
    return binding?.type ?? 'none';
  }

  function setBindingType(value: string): void {
    if (value === 'none') {
      patchWidget({ binding: undefined, maxValue: undefined });
    } else if (value === 'variable') {
      const variable = numericVariables[0]?.id ?? project.variables[0]?.id ?? 0;
      patchWidget({ binding: { type: 'variable', variable } });
    } else if (value === 'hearts') {
      patchWidget({ binding: { type: 'hearts' }, maxValue: selectedWidget?.maxValue ?? 3 });
    } else if (value === 'timer') {
      patchWidget({ binding: { type: 'timer' } });
    }
  }

  function setActionType(value: string): void {
    if (!selectedWidget) return;
    let action: UiActionDto;
    if (value === 'startScene') {
      const scene = project.scenes.find((item) => item.id === activeSceneId)?.id ?? project.scenes[0]?.id ?? 0;
      action = { type: 'startScene', scene };
    } else if (value === 'changeScene') {
      const scene = activeSceneId ?? project.scenes[0]?.id ?? 0;
      action = { type: 'changeScene', scene };
    } else if (value === 'openScreen') {
      const target =
        screens.find((screen) => screen.id !== activeScreen?.id)?.id ?? activeScreen?.id ?? 0;
      action = { type: 'openScreen', screen: target };
    } else {
      action = { type: value as UiActionDto['type'] } as UiActionDto;
    }
    patchWidget({ action });
  }

  function logicalRect(widget: UiWidgetDto, mirror: boolean): { left: number; top: number; width: number; height: number } {
    let anchor = widget.anchor;
    if (mirror) {
      if (anchor === 'topLeft') anchor = 'topRight';
      else if (anchor === 'topRight') anchor = 'topLeft';
      else if (anchor === 'middleLeft') anchor = 'middleRight';
      else if (anchor === 'middleRight') anchor = 'middleLeft';
      else if (anchor === 'bottomLeft') anchor = 'bottomRight';
      else if (anchor === 'bottomRight') anchor = 'bottomLeft';
    }
    let x = widget.x;
    if (mirror && (anchor === 'topCenter' || anchor === 'center' || anchor === 'bottomCenter')) x = -x;
    let left: number;
    if (anchor === 'topLeft' || anchor === 'middleLeft' || anchor === 'bottomLeft') left = x;
    else if (anchor === 'topRight' || anchor === 'middleRight' || anchor === 'bottomRight') left = 1600 - x - widget.width;
    else left = 800 + x - widget.width / 2;
    let top: number;
    if (anchor === 'topLeft' || anchor === 'topCenter' || anchor === 'topRight') top = widget.y;
    else if (anchor === 'bottomLeft' || anchor === 'bottomCenter' || anchor === 'bottomRight') top = 900 - widget.y - widget.height;
    else top = 450 + widget.y - widget.height / 2;
    return { left, top, width: widget.width, height: widget.height };
  }

  function widgetStyle(widget: UiWidgetDto): string {
    let rect = logicalRect(widget, lang === 'fa');
    if (drag && drag.id === widget.id) {
      rect = { ...rect, left: rect.left + drag.dx, top: rect.top + drag.dy };
    }
    return `left:${(rect.left / 1600) * 100}%;top:${(rect.top / 900) * 100}%;width:${(rect.width / 1600) * 100}%;height:${(rect.height / 900) * 100}%;font-size:${widget.fontSize / 16}cqw;`;
  }

  function startDrag(event: PointerEvent, widget: UiWidgetDto): void {
    if (event.button !== 0) return;
    event.stopPropagation();
    selectedWidgetId = widget.id;
    const startX = event.clientX;
    const startY = event.clientY;
    const rect = stageEl?.getBoundingClientRect();
    const move = (moveEvent: PointerEvent) => {
      if (!rect || rect.width <= 0 || rect.height <= 0) return;
      const dx = ((moveEvent.clientX - startX) / rect.width) * 1600;
      const dy = ((moveEvent.clientY - startY) / rect.height) * 900;
      drag = { id: widget.id, startX, startY, dx, dy };
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      const finished = drag;
      drag = null;
      if (!finished || finished.id !== widget.id) return;
      if (Math.abs(finished.dx) < 0.5 && Math.abs(finished.dy) < 0.5) return;
      const displayed = logicalRect(widget, lang === 'fa');
      const newLeft = displayed.left + finished.dx;
      const newTop = displayed.top + finished.dy;
      const anchor = widget.anchor;
      let x: number;
      if (anchor === 'topLeft' || anchor === 'middleLeft' || anchor === 'bottomLeft') x = newLeft;
      else if (anchor === 'topRight' || anchor === 'middleRight' || anchor === 'bottomRight') x = 1600 - newLeft - widget.width;
      else x = newLeft + widget.width / 2 - 800;
      if (lang === 'fa' && (anchor === 'topCenter' || anchor === 'center' || anchor === 'bottomCenter')) x = -x;
      let y: number;
      if (anchor === 'topLeft' || anchor === 'topCenter' || anchor === 'topRight') y = newTop;
      else if (anchor === 'bottomLeft' || anchor === 'bottomCenter' || anchor === 'bottomRight') y = 900 - newTop - widget.height;
      else y = newTop + widget.height / 2 - 450;
      patchWidget({ x: Math.round(x), y: Math.round(y) });
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }

  onMount(() => () => {
    drag = null;
  });

  function widgetText(widget: UiWidgetDto): string {
    if (lang === 'en' && widget.textEn) return widget.textEn;
    return widget.text;
  }

  function bindingDisplay(widget: UiWidgetDto): string {
    if (!widget.binding) return widgetText(widget);
    if (widget.binding.type === 'hearts') return '';
    if (widget.binding.type === 'timer') return '0:00';
    return `${widgetText(widget)} 0`;
  }
</script>

<div class="ui-panel" data-testid="ui-panel">
  <div class="section-head">
    <h3>{u.title}</h3>
    <p>{u.subtitle}</p>
  </div>

  <section class="ui-card" data-testid="ui-screens-card">
    <div class="card-head">
      <h4>{u.screens}</h4>
      <button type="button" class="mini-btn primary" data-testid="ui-add-screen" onclick={() => void addScreen()}>
        <Icon name="plus" size={13} />
        <span>{u.newScreen}</span>
      </button>
    </div>
    {#if screens.length === 0}
      <p class="empty-note">{u.noWidget}</p>
    {:else}
      <div class="screen-chips">
        {#each screens as screen, index (screen.id)}
          <button
            type="button"
            class="screen-chip {index === activeScreenIndex ? 'active' : ''}"
            data-testid="ui-screen-{index}"
            data-kind={screen.kind}
            onclick={() => {
              activeScreenIndex = index;
              selectedWidgetId = null;
            }}
          >
            <span>{screen.name}</span>
            <em>{lang === 'fa' ? screenLabelFa(screen.kind) : screenLabelEn(screen.kind)}</em>
          </button>
        {/each}
      </div>
      {#if activeScreen}
        <div class="field-grid">
          <label class="field">
            <span>{u.screenName}</span>
            <input
              type="text"
              value={activeScreen.name}
              data-testid="ui-screen-name"
              onchange={(event) => patchScreen({ name: event.currentTarget.value.trim() || activeScreen.name })}
            />
          </label>
          <label class="field">
            <span>{u.screenKind}</span>
            <select
              value={activeScreen.kind}
              data-testid="ui-screen-kind"
              onchange={(event) =>
                patchScreen({ kind: event.currentTarget.value as UiScreenDto['kind'] })}
            >
              {#each SCREEN_KINDS as kind (kind)}
                <option value={kind}>{lang === 'fa' ? screenLabelFa(kind) : screenLabelEn(kind)}</option>
              {/each}
            </select>
          </label>
        </div>
        <button type="button" class="mini-btn danger" data-testid="ui-delete-screen" onclick={() => void removeScreen()}>
          {u.deleteScreen}
        </button>
      {/if}
    {/if}
  </section>

  {#if activeScreen}
    <section class="ui-card" data-testid="ui-frame-card">
      <div class="card-head">
        <h4>{u.frame}</h4>
        <div class="frame-chips">
          <button type="button" class="frame-chip {framePreset === 'pc' ? 'active' : ''}" data-testid="ui-frame-pc" onclick={() => (framePreset = 'pc')}>{u.framePc}</button>
          <button type="button" class="frame-chip {framePreset === 'phone' ? 'active' : ''}" data-testid="ui-frame-phone" onclick={() => (framePreset = 'phone')}>{u.framePhone}</button>
          <button type="button" class="frame-chip {framePreset === 'phoneLandscape' ? 'active' : ''}" data-testid="ui-frame-phone-landscape" onclick={() => (framePreset = 'phoneLandscape')}>{u.framePhoneLandscape}</button>
        </div>
      </div>
      <div class="preview-wrap preset-{framePreset}" data-testid="ui-preview-wrap">
        <div
          class="ui-stage {framePreset === 'phone' || framePreset === 'phoneLandscape' ? 'phone-shell' : ''}"
          bind:this={stageEl}
          data-testid="ui-stage"
          role="presentation"
          onpointerdown={() => (selectedWidgetId = null)}
        >
          <div class="safe-area" aria-hidden="true"></div>
          {#each activeScreen.widgets as widget (widget.id)}
            <div
              class="stage-widget kind-{widget.kind} style-{widget.style} {selectedWidgetId === widget.id ? 'selected' : ''}"
              style={widgetStyle(widget)}
              data-testid="ui-widget-{widget.id}"
              data-widget-name={widget.name}
              role="presentation"
              onpointerdown={(event) => startDrag(event, widget)}
            >
              {#if widget.kind === 'button'}
                <span class="preview-btn">{widgetText(widget)}</span>
              {:else if widget.kind === 'bar' && widget.binding?.type === 'hearts'}
                <span class="preview-hearts">
                  {#each Array(Math.max(1, Math.round(widget.maxValue ?? 3))) as _, index (index)}
                    <Icon name="heart" size={13} />
                  {/each}
                </span>
              {:else if widget.kind === 'bar'}
                <span class="preview-bar"><i></i></span>
              {:else if widget.kind === 'image'}
                {#if widget.image !== undefined && assetUrl(spriteAssets.find((a) => a.id === widget.image)?.path ?? '')}
                  <img src={assetUrl(spriteAssets.find((a) => a.id === widget.image)?.path ?? '')} alt="" draggable="false" />
                {:else}
                  <span class="preview-placeholder"><Icon name="assets" size={18} /></span>
                {/if}
              {:else if widget.kind === 'joystick'}
                <span class="preview-joystick"><i></i></span>
              {:else}
                <span class="preview-text">{bindingDisplay(widget)}</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>
      <p class="card-note">{u.safeAreaNote}</p>
    </section>

    <section class="ui-card" data-testid="ui-palette-card">
      <h4>{u.palette}</h4>
      <div class="palette-grid">
        {#each KINDS as kind (kind)}
          <button
            type="button"
            class="palette-chip"
            data-testid="ui-add-{kind}"
            onclick={() => void addWidget(kind)}
          >
            <Icon name={KIND_ICON[kind]} size={15} />
            <span>{u.kinds[kind]}</span>
          </button>
        {/each}
      </div>
    </section>

    <section class="ui-card" data-testid="ui-properties-card">
      <h4>{u.properties}</h4>
      {#if selectedWidget}
        <div class="field-grid">
          <label class="field">
            <span>{u.widgetName}</span>
            <input
              type="text"
              value={selectedWidget.name}
              data-testid="ui-prop-name"
              onchange={(event) => patchWidget({ name: event.currentTarget.value.trim() || selectedWidget!.name })}
            />
          </label>
          <label class="field">
            <span>{u.style}</span>
            <select
              value={selectedWidget.style}
              data-testid="ui-prop-style"
              onchange={(event) => patchWidget({ style: event.currentTarget.value as UiStyleDto })}
            >
              {#each STYLES as style (style)}
                <option value={style}>{u.styles[style]}</option>
              {/each}
            </select>
          </label>
          <label class="field">
            <span>{u.label}</span>
            <input
              type="text"
              value={selectedWidget.text}
              data-testid="ui-prop-text"
              onchange={(event) => patchWidget({ text: event.currentTarget.value })}
            />
          </label>
          <label class="field">
            <span>{u.labelEn}</span>
            <input
              type="text"
              value={selectedWidget.textEn ?? ''}
              data-testid="ui-prop-text-en"
              onchange={(event) => patchWidget({ textEn: event.currentTarget.value })}
            />
          </label>
        </div>
        <div class="field-grid cols-4">
          <label class="field">
            <span>{u.x}</span>
            <input type="number" value={Math.round(selectedWidget.x)} data-testid="ui-prop-x" onchange={(event) => patchWidget({ x: num(event) })} />
          </label>
          <label class="field">
            <span>{u.y}</span>
            <input type="number" value={Math.round(selectedWidget.y)} data-testid="ui-prop-y" onchange={(event) => patchWidget({ y: num(event) })} />
          </label>
          <label class="field">
            <span>{u.width}</span>
            <input type="number" min="1" value={Math.round(selectedWidget.width)} data-testid="ui-prop-width" onchange={(event) => patchWidget({ width: Math.max(1, num(event)) })} />
          </label>
          <label class="field">
            <span>{u.height}</span>
            <input type="number" min="1" value={Math.round(selectedWidget.height)} data-testid="ui-prop-height" onchange={(event) => patchWidget({ height: Math.max(1, num(event)) })} />
          </label>
        </div>
        <div class="field-grid">
          <label class="field">
            <span>{u.anchor}</span>
            <select value={selectedWidget.anchor} data-testid="ui-prop-anchor" onchange={(event) => patchWidget({ anchor: event.currentTarget.value as UiAnchorDto })}>
              {#each ANCHORS as anchor (anchor)}
                <option value={anchor}>{u.anchors[anchor]}</option>
              {/each}
            </select>
          </label>
          <label class="field">
            <span>{u.fontSize}</span>
            <input type="number" min="8" max="96" value={Math.round(selectedWidget.fontSize)} data-testid="ui-prop-font-size" onchange={(event) => patchWidget({ fontSize: Math.max(8, Math.min(96, num(event))) })} />
          </label>
        </div>
        <div class="field-grid">
          <label class="field">
            <span>{u.binding}</span>
            <select value={bindingType(selectedWidget.binding)} data-testid="ui-prop-binding" onchange={(event) => setBindingType(event.currentTarget.value)}>
              <option value="none">{u.bindingNone}</option>
              <option value="variable">{u.bindingVariable}</option>
              <option value="hearts">{u.bindingHearts}</option>
              <option value="timer">{u.bindingTimer}</option>
            </select>
          </label>
          {#if selectedWidget.binding?.type === 'variable'}
            <label class="field">
              <span>{u.variable}</span>
              <select
                value={selectedWidget.binding.variable}
                data-testid="ui-prop-variable"
                onchange={(event) => patchWidget({ binding: { type: 'variable', variable: num(event) } })}
              >
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
            </label>
          {:else if selectedWidget.kind === 'bar'}
            <label class="field">
              <span>{u.bindingHearts}</span>
              <input type="number" min="1" value={selectedWidget.maxValue ?? 3} data-testid="ui-prop-max-value" onchange={(event) => patchWidget({ maxValue: Math.max(1, num(event)) })} />
            </label>
          {:else if selectedWidget.kind === 'image'}
            <label class="field">
              <span>{u.imageAsset}</span>
              <select
                value={selectedWidget.image ?? ''}
                data-testid="ui-prop-image"
                onchange={(event) => patchWidget({ image: event.currentTarget.value === '' ? undefined : Number(event.currentTarget.value) })}
              >
                <option value="">{u.noImage}</option>
                {#each spriteAssets as asset (asset.id)}
                  <option value={asset.id}>{asset.name}</option>
                {/each}
              </select>
            </label>
          {/if}
        </div>
        {#if selectedWidget.kind === 'button' || selectedWidget.action.type !== 'none'}
          <div class="field-grid">
            <label class="field">
              <span>{u.action}</span>
              <select value={selectedWidget.action.type} data-testid="ui-prop-action" onchange={(event) => setActionType(event.currentTarget.value)}>
                {#each ACTIONS as actionType (actionType)}
                  <option value={actionType}>{ACTION_LABEL[actionType]}</option>
                {/each}
              </select>
            </label>
            {#if selectedWidget.action.type === 'changeScene' || selectedWidget.action.type === 'startScene'}
              <label class="field">
                <span>{u.targetScene}</span>
                <select
                  value={selectedWidget.action.scene}
                  data-testid="ui-prop-target-scene"
                  onchange={(event) => patchWidget({ action: { type: selectedWidget.action.type === 'startScene' ? 'startScene' : 'changeScene', scene: num(event) } })}
                >
                  {#each project.scenes as scene (scene.id)}
                    <option value={scene.id}>{scene.name}</option>
                  {/each}
                </select>
              </label>
            {:else if selectedWidget.action.type === 'openScreen'}
              <label class="field">
                <span>{u.targetScreen}</span>
                <select
                  value={selectedWidget.action.screen}
                  data-testid="ui-prop-target-screen"
                  onchange={(event) => patchWidget({ action: { type: 'openScreen', screen: num(event) } })}
                >
                  {#each screens as screen (screen.id)}
                    <option value={screen.id}>{screen.name}</option>
                  {/each}
                </select>
              </label>
            {/if}
          </div>
        {/if}
        <button type="button" class="mini-btn danger" data-testid="ui-delete-widget" onclick={deleteWidget}>
          <Icon name="trash" size={13} />
          <span>{u.deleteWidget}</span>
        </button>
      {:else}
        <p class="empty-note" data-testid="ui-no-widget">{u.noWidget}</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .ui-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-bottom: 16px;
  }
  .section-head h3 {
    margin: 0 0 4px;
    font-size: 15px;
  }
  .section-head p,
  .card-note,
  .empty-note {
    margin: 0;
    font-size: 12px;
    line-height: 1.65;
    color: var(--muted);
  }
  .ui-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgb(17 20 30 / 0.88);
  }
  .ui-card h4 {
    margin: 0;
    font-size: 13px;
  }
  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .screen-chips,
  .frame-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .screen-chip,
  .frame-chip {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 5px 9px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: #0b1220;
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .screen-chip em {
    font-style: normal;
    font-size: 9px;
    color: var(--muted);
  }
  .screen-chip.active,
  .frame-chip.active {
    border-color: var(--accent);
    background: rgb(95 208 255 / 0.16);
    color: #d9f4ff;
  }
  .field-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .field-grid.cols-4 {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
    color: var(--muted);
  }
  .field input,
  .field select {
    width: 100%;
    min-width: 0;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: #0b1220;
    color: var(--text);
    padding: 6px 7px;
    font: inherit;
    font-size: 12px;
  }
  .mini-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: #16233a;
    color: inherit;
    font: inherit;
    font-size: 11px;
    padding: 6px 10px;
    cursor: pointer;
    align-self: flex-start;
  }
  .mini-btn.primary {
    background: var(--accent);
    color: #06121f;
    font-weight: 700;
    border-color: transparent;
  }
  .mini-btn.danger {
    color: #ffb4c0;
    border-color: rgb(255 93 122 / 0.4);
  }
  .preview-wrap {
    display: flex;
    justify-content: center;
    padding: 8px;
    border-radius: 10px;
    background: #080b12;
    border: 1px solid var(--border);
  }
  .ui-stage {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    container-type: size;
    border-radius: 8px;
    border: 1px solid rgb(95 208 255 / 0.35);
    background:
      radial-gradient(circle at 50% 38%, rgb(77 163 255 / 0.16), transparent 60%),
      #0f1524;
    overflow: hidden;
    user-select: none;
    touch-action: none;
  }
  .ui-stage.phone-shell {
    border-radius: 18px;
    border: 3px solid #28344d;
    box-shadow: 0 0 0 3px #0d1320;
  }
  .preset-phone .ui-stage {
    width: 150px;
    aspect-ratio: 9 / 16;
  }
  .safe-area {
    position: absolute;
    inset: 4%;
    border: 1px dashed rgb(143 227 255 / 0.35);
    border-radius: 6px;
    pointer-events: none;
  }
  .stage-widget {
    position: absolute;
    display: flex;
    align-items: center;
    justify-content: center;
    box-sizing: border-box;
    cursor: grab;
    color: var(--text);
    text-align: center;
    line-height: 1.3;
    overflow: hidden;
  }
  .stage-widget.selected {
    outline: 2px solid #ffb020;
    outline-offset: 2px;
    border-radius: 6px;
  }
  .stage-widget.style-primary {
    color: #f4f8ff;
    font-weight: 800;
  }
  .stage-widget.style-secondary {
    color: var(--muted);
  }
  .stage-widget.style-danger {
    color: #ff7a90;
    font-weight: 700;
  }
  .preview-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: #1d2029;
    font-weight: 700;
    pointer-events: none;
  }
  .style-primary .preview-btn {
    border-color: rgb(77 163 255 / 0.75);
    background: linear-gradient(180deg, #5cb0ff, #3d86e0);
    color: #07111f;
  }
  .style-danger .preview-btn {
    background: #ff5d7a;
    color: #23070f;
  }
  .preview-hearts {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.85);
    color: #ff5d7a;
    width: 100%;
    height: 100%;
    box-sizing: border-box;
  }
  .preview-bar {
    display: block;
    width: 100%;
    height: 100%;
    padding: 3px;
    box-sizing: border-box;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.85);
  }
  .preview-bar i {
    display: block;
    width: 65%;
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, #5fd0ff, #3d86e0);
  }
  .stage-widget img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    image-rendering: pixelated;
    pointer-events: none;
  }
  .preview-placeholder {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    border: 1px dashed var(--border);
    border-radius: 8px;
    color: var(--muted);
  }
  .preview-joystick {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    border-radius: 50%;
    border: 2px solid rgb(255 255 255 / 0.25);
    background: rgb(20 22 29 / 0.4);
  }
  .preview-joystick i {
    display: block;
    width: 36%;
    height: 36%;
    border-radius: 50%;
    background: rgb(143 227 255 / 0.75);
  }
  .palette-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
  }
  .palette-chip {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    padding: 7px 4px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: #0b1220;
    color: inherit;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .palette-chip:hover {
    border-color: var(--accent);
  }
</style>
