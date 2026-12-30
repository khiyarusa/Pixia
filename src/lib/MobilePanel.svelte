<script lang="ts">
  import type { Lang } from './i18n';
  import type {
    CommandDto,
    MobileOrientationDto,
    MobileSettingsDto,
    ProjectDto,
    TouchActionDto,
    TouchControlDto,
    TouchControlKindDto,
  } from './bridge';
  import Icon from './Icon.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, onApply }: Props = $props();
  const CB_PALETTES = ['default', 'protanopia', 'deuteranopia', 'tritanopia'] as const;
  type CbPalette = (typeof CB_PALETTES)[number];
  const CB_LABELS = {
    fa: { default: 'رنگ عادی', protanopia: 'رنگ سرخ‌کوری', deuteranopia: 'رنگ سبزکوری', tritanopia: 'رنگ آبی‌کوری', title: 'رنگ‌بندی دسترسی' },
    en: { default: 'Default palette', protanopia: 'Protanopia palette', deuteranopia: 'Deuteranopia palette', tritanopia: 'Tritanopia palette', title: 'Accessible colours' },
  } as const;
  function initialPalette(): CbPalette {
    const attr = document.documentElement.dataset.cbPalette;
    return attr && (CB_PALETTES as readonly string[]).includes(attr) ? (attr as CbPalette) : 'default';
  }
  let cbPalette = $state<CbPalette>(initialPalette());
  function cyclePalette(): void {
    const index = CB_PALETTES.indexOf(cbPalette);
    const next = CB_PALETTES[(index + 1) % CB_PALETTES.length] ?? 'default';
    cbPalette = next;
    document.documentElement.dataset.cbPalette = next;
    try { window.localStorage.setItem('pixia.cbPalette', next); } catch { /* best effort */ }
  }
  const COPY_LOCAL = {
    fa: {
      orientation: 'جهت صفحه',
      orientAuto: 'خودکار',
      orientLandscape: 'افقی',
      orientPortrait: 'عمودی',
      safeArea: 'حاشیهٔ امن (نوار گوشی و ناچ)',
      lowTier: 'کیفیت کم روی گوشی ضعیف',
      lowTierHint: 'روی گوشی‌های ضعیف ذرات و رزولوشن کم می‌شود ولی بازی همون بازی می‌مونه.',
      layout: 'چیدمان کنترل‌ها',
      layoutHint: 'دکمه‌ای رو انتخاب کن و روی کادر بکش تا جاش عوض بشه.',
      addJoystick: 'جوی‌استیک',
      addJump: 'پرش',
      addDash: 'جهش',
      addFire: 'شلیک',
      deleteControl: 'برداشتن کنترل',
      reset: 'برگردون به حالت پیش‌فرض',
      selected: 'کنترل انتخاب‌شده',
      labelFa: 'برچسب فارسی',
      labelEn: 'برچسب انگلیسی',
    },
    en: {
      orientation: 'Screen orientation',
      orientAuto: 'Auto',
      orientLandscape: 'Landscape',
      orientPortrait: 'Portrait',
      safeArea: 'Safe-area notch inset',
      lowTier: 'Low quality on weak phones',
      lowTierHint: 'Weak phones get fewer particles and a lower render scale; the game itself stays the same.',
      layout: 'Control layout',
      layoutHint: 'Select a control and drag it on the frame to move it.',
      addJoystick: 'Joystick',
      addJump: 'Jump',
      addDash: 'Dash',
      addFire: 'Fire',
      deleteControl: 'Remove control',
      reset: 'Reset defaults',
      selected: 'Selected control',
      labelFa: 'Persian label',
      labelEn: 'English label',
    },
  } as const;
  const copy = $derived(COPY_LOCAL[lang]);

  interface Point {
    x: number;
    y: number;
    width: number;
    height: number;
  }
  const DEFAULTS: TouchControlDto[] = [
    { key: 'move', kind: 'joystick', action: 'move', x: 32, y: 360, width: 132, height: 132, labelFa: 'حرکت', labelEn: 'Move' },
    { key: 'jump', kind: 'button', action: 'jump', x: 760, y: 356, width: 112, height: 112, labelFa: 'پرش', labelEn: 'Jump' },
    { key: 'dash', kind: 'button', action: 'dash', x: 850, y: 236, width: 88, height: 88, labelFa: 'جهش', labelEn: 'Dash' },
    { key: 'fire', kind: 'button', action: 'fire', x: 648, y: 404, width: 84, height: 84, labelFa: 'شلیک', labelEn: 'Fire' },
  ];
  const settings = $derived<MobileSettingsDto>(
    project.mobile ?? { orientation: 'landscape', safeAreaInset: 16, defaultLowTier: true },
  );
  const controls = $derived<TouchControlDto[]>(
    (project.touchControls ?? DEFAULTS).map((item) => ({ ...item })),
  );
  let selectedKey = $state('move');
  let frameEl = $state<HTMLDivElement | null>(null);
  let dragState: { key: string; startX: number; startY: number; originX: number; originY: number; draft: TouchControlDto[] } | null = null;
  let draftControls = $state<TouchControlDto[] | null>(null);
  const shown = $derived(draftControls ?? controls);
  const selected = $derived(shown.find((item) => item.key === selectedKey) ?? shown[0] ?? null);

  function clamp(value: number, min: number, max: number): number {
    return Math.max(min, Math.min(max, Math.round(value)));
  }

  function applySettings(patch: Partial<MobileSettingsDto>): void {
    const next: MobileSettingsDto = { ...settings, ...patch };
    void onApply(
      [{ type: 'setMobileSettings', settings: next }],
      'تنظیم نمایش موبایل',
      'Tune phone display',
    );
  }

  function commitControls(next: TouchControlDto[]): void {
    draftControls = null;
    void onApply(
      [{ type: 'setTouchControls', controls: next }],
      'تنظیم دکمه‌های لمسی',
      'Tune touch controls',
    );
  }

  function updateControl(key: string, patch: Partial<TouchControlDto>, commit = true): void {
    const next = shown.map((item) => (item.key === key ? { ...item, ...patch } : item));
    if (commit) commitControls(next);
    else draftControls = next;
  }

  function addControl(kind: TouchControlKindDto, action: TouchActionDto, base: string): void {
    let n = 1;
    while (shown.some((item) => item.key === `${base}-${n}`)) n += 1;
    const key = `${base}-${n}`;
    const labels: Record<string, [string, string]> = {
      move: ['حرکت', 'Move'],
      jump: ['پرش', 'Jump'],
      dash: ['جهش', 'Dash'],
      fire: ['شلیک', 'Fire'],
      pause: ['مکث', 'Pause'],
      interact: ['گفت‌وگو', 'Interact'],
    };
    const [labelFa, labelEn] = labels[action] ?? ['دکمه', 'Button'];
    if (shown.length >= 12) return;
    const control: TouchControlDto = {
      key,
      kind,
      action,
      x: kind === 'joystick' ? 32 : 460,
      y: kind === 'joystick' ? 360 : 300,
      width: kind === 'joystick' ? 132 : 96,
      height: kind === 'joystick' ? 132 : 96,
      labelFa,
      labelEn,
    };
    selectedKey = key;
    commitControls([...shown, control]);
  }

  function startDrag(event: PointerEvent, control: TouchControlDto): void {
    event.preventDefault();
    event.stopPropagation();
    selectedKey = control.key;
    if (!frameEl) return;
    const rect = frameEl.getBoundingClientRect();
    const scale = rect.width / 960;
    dragState = {
      key: control.key,
      startX: event.clientX,
      startY: event.clientY,
      originX: control.x,
      originY: control.y,
      draft: shown.map((item) => ({ ...item })),
    };
    draftControls = dragState.draft;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    void scale;
  }

  function moveDrag(event: PointerEvent): void {
    if (!dragState || !frameEl) return;
    event.preventDefault();
    const rect = frameEl.getBoundingClientRect();
    const scale = rect.width / 960;
    if (scale <= 0) return;
    const dx = (event.clientX - dragState.startX) / scale;
    const dy = (event.clientY - dragState.startY) / scale;
    const current = dragState.draft.find((item) => item.key === dragState?.key);
    if (!current) return;
    const nx = clamp(dragState.originX + dx, 0, 960 - current.width);
    const ny = clamp(dragState.originY + dy, 0, 540 - current.height);
    draftControls = dragState.draft.map((item) =>
      item.key === dragState?.key ? { ...item, x: nx, y: ny } : item,
    );
  }

  function endDrag(): void {
    if (!dragState) return;
    const final = draftControls ?? shown;
    dragState = null;
    const changed = final.some((item, index) => {
      const before = controls[index];
      return !before || before.x !== item.x || before.y !== item.y;
    });
    if (changed && final.length > 0) {
      const key = selectedKey;
      const picked = final.find((item) => item.key === key);
      if (picked && picked.x !== selected?.x) {
        commitControls(final);
      } else {
        commitControls(final);
      }
    } else {
      draftControls = null;
    }
  }

  const ORIENTATIONS: readonly MobileOrientationDto[] = ['landscape', 'portrait', 'auto'];
  function orientLabel(value: MobileOrientationDto): string {
    if (value === 'portrait') return copy.orientPortrait;
    if (value === 'auto') return copy.orientAuto;
    return copy.orientLandscape;
  }
</script>

<div class="mobile-panel" data-testid="mobile-panel">
  <section class="card">
    <h3>{CB_LABELS[lang].title}</h3>
    <button type="button" class="seg-btn palette-cycle" data-testid="editor-palette" data-palette={cbPalette} aria-label={CB_LABELS[lang][cbPalette]} onclick={cyclePalette}>
      <Icon name="sparkle" size={14} />
      <span>{CB_LABELS[lang][cbPalette]}</span>
    </button>
  </section>

  <section class="card">
    <h3>{copy.orientation}</h3>
    <div class="segmented" role="group" aria-label={copy.orientation}>
      {#each ORIENTATIONS as value (value)}
        <button
          type="button"
          class="seg-btn {settings.orientation === value ? 'active' : ''}"
          data-testid="mobile-orientation-{value}"
          aria-pressed={settings.orientation === value}
          onclick={() => applySettings({ orientation: value })}
        >
          {orientLabel(value)}
        </button>
      {/each}
    </div>
  </section>

  <section class="card">
    <label class="field">
      <span>{copy.safeArea}: <strong data-testid="mobile-safe-value">{settings.safeAreaInset}</strong></span>
      <input
        type="range"
        min="0"
        max="64"
        step="4"
        value={settings.safeAreaInset}
        data-testid="mobile-safe-area"
        onchange={(event) => applySettings({ safeAreaInset: Number(event.currentTarget.value) })}
      />
    </label>
    <label class="check-row">
      <input
        type="checkbox"
        checked={settings.defaultLowTier}
        data-testid="mobile-low-tier"
        onchange={(event) => applySettings({ defaultLowTier: event.currentTarget.checked })}
      />
      <span>{copy.lowTier}</span>
    </label>
    <p class="hint">{copy.lowTierHint}</p>
  </section>

  <section class="card">
    <div class="layout-head">
      <h3>{copy.layout}</h3>
      <button
        type="button"
        class="mini-btn"
        data-testid="mobile-reset"
        onclick={() => commitControls(DEFAULTS.map((item) => ({ ...item })))}
      >
        <Icon name="undo" size={14} />
        <span>{copy.reset}</span>
      </button>
    </div>
    <p class="hint">{copy.layoutHint}</p>
    <div
      class="phone-frame {settings.orientation === 'portrait' ? 'portrait' : ''}"
      bind:this={frameEl}
      data-testid="mobile-frame"
      style="--safe:{settings.safeAreaInset}"
    >
      <span class="safe-guide" aria-hidden="true"></span>
      {#each shown as control (control.key)}
        <button
          type="button"
          class="touch-chip {control.kind} {selectedKey === control.key ? 'selected' : ''}"
          data-testid="mobile-control-{control.key}"
          aria-label={lang === 'fa' ? control.labelFa : control.labelEn}
          style="left:{(control.x / 960) * 100}%; top:{(control.y / 540) * 100}%; width:{(control.width / 960) * 100}%; height:{(control.height / 540) * 100}%"
          onpointerdown={(event) => startDrag(event, control)}
          onpointermove={moveDrag}
          onpointerup={endDrag}
          onpointercancel={endDrag}
        >
          {#if control.kind === 'joystick'}<span class="stick-dot" aria-hidden="true"></span>{:else}{lang === 'fa' ? control.labelFa : control.labelEn}{/if}
        </button>
      {/each}
    </div>
    <div class="add-row">
      <button type="button" class="mini-btn" data-testid="mobile-add-joystick" onclick={() => addControl('joystick', 'move', 'stick')}>
        <Icon name="plus" size={13} /><span>{copy.addJoystick}</span>
      </button>
      <button type="button" class="mini-btn" data-testid="mobile-add-jump" onclick={() => addControl('button', 'jump', 'jump')}>
        <Icon name="plus" size={13} /><span>{copy.addJump}</span>
      </button>
      <button type="button" class="mini-btn" data-testid="mobile-add-dash" onclick={() => addControl('button', 'dash', 'dash')}>
        <Icon name="plus" size={13} /><span>{copy.addDash}</span>
      </button>
      <button type="button" class="mini-btn" data-testid="mobile-add-fire" onclick={() => addControl('button', 'fire', 'fire')}>
        <Icon name="plus" size={13} /><span>{copy.addFire}</span>
      </button>
    </div>
  </section>

  {#if selected}
    <section class="card">
      <h3>{copy.selected}: {selected.key}</h3>
      <div class="coord-row">
        <label class="field small">
          <span>X</span>
          <input
            type="number"
            min="0"
            max={960 - selected.width}
            value={selected.x}
            data-testid="mobile-x"
            onchange={(event) => updateControl(selected.key, { x: clamp(Number(event.currentTarget.value), 0, 960 - (selected?.width ?? 96)) })}
          />
        </label>
        <label class="field small">
          <span>Y</span>
          <input
            type="number"
            min="0"
            max={540 - selected.height}
            value={selected.y}
            data-testid="mobile-y"
            onchange={(event) => updateControl(selected.key, { y: clamp(Number(event.currentTarget.value), 0, 540 - (selected?.height ?? 96)) })}
          />
        </label>
      </div>
      <label class="field">
        <span>{copy.labelFa}</span>
        <input
          type="text"
          value={selected.labelFa}
          data-testid="mobile-label-fa"
          onchange={(event) => updateControl(selected.key, { labelFa: event.currentTarget.value.slice(0, 40) })}
        />
      </label>
      <label class="field">
        <span>{copy.labelEn}</span>
        <input
          type="text"
          value={selected.labelEn}
          data-testid="mobile-label-en"
          onchange={(event) => updateControl(selected.key, { labelEn: event.currentTarget.value.slice(0, 40) })}
        />
      </label>
      <button
        type="button"
        class="danger-btn"
        data-testid="mobile-delete"
        disabled={shown.length <= 1}
        onclick={() => {
          const remaining = shown.filter((item) => item.key !== selected.key);
          selectedKey = remaining[0]?.key ?? '';
          commitControls(remaining);
        }}
      >
        <Icon name="trash" size={14} />
        <span>{copy.deleteControl}</span>
      </button>
    </section>
  {/if}
</div>

<style>
  .mobile-panel { display: grid; gap: 10px; font-size: 12px; }
  .card { border: 1px solid var(--border); border-radius: 12px; padding: 10px; background: var(--panel-2, rgb(255 255 255 / 0.02)); display: grid; gap: 8px; }
  h3 { margin: 0; font-size: 12px; color: var(--text, #eef); font-weight: 700; }
  .segmented { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; }
  .seg-btn, .mini-btn, .danger-btn { border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text, #eef); padding: 6px 8px; font: inherit; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 4px; }
  .seg-btn.active { border-color: var(--accent, #8fe3ff); background: rgb(143 227 255 / 0.16); color: var(--accent, #8fe3ff); }
  .field { display: grid; gap: 4px; color: var(--muted, #9aa4b2); }
  .field input[type='text'], .field input[type='number'] { width: 100%; border: 1px solid var(--border); border-radius: 8px; background: var(--bg-2, #12151d); color: var(--text, #eef); padding: 6px 8px; font: inherit; }
  .check-row { display: flex; align-items: center; gap: 8px; color: var(--text, #eef); }
  .hint { margin: 0; color: var(--muted, #9aa4b2); line-height: 1.6; }
  .layout-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .phone-frame { position: relative; width: 100%; aspect-ratio: 16 / 9; border: 1px solid var(--border); border-radius: 12px; background: linear-gradient(135deg, rgb(30 38 58 / 0.9), rgb(15 20 34 / 0.95)); overflow: hidden; touch-action: none; }
  .phone-frame.portrait { aspect-ratio: 9 / 14; max-width: 62%; margin: 0 auto; }
  .safe-guide { position: absolute; inset: calc(var(--safe) * 1px); border: 1px dashed rgb(143 227 255 / 0.28); border-radius: 8px; pointer-events: none; }
  .touch-chip { position: absolute; border-radius: 50%; border: 1.5px solid rgb(255 255 255 / 0.45); background: rgb(20 26 40 / 0.55); color: #f4f8ff; font-size: 10px; font-weight: 700; display: flex; align-items: center; justify-content: center; cursor: grab; touch-action: none; padding: 0; }
  .touch-chip.joystick { background: rgb(24 52 78 / 0.55); }
  .stick-dot { width: 36%; height: 36%; border-radius: 50%; background: rgb(143 227 255 / 0.72); border: 1.5px solid rgb(255 255 255 / 0.55); }
  .touch-chip.selected { border-color: var(--accent, #8fe3ff); box-shadow: 0 0 0 2px rgb(143 227 255 / 0.28); }
  .add-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .mini-btn { font-size: 11px; padding: 5px 7px; }
  .coord-row { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .danger-btn { color: #ffb3b3; border-color: rgb(255 120 120 / 0.45); font-size: 11px; }
  .danger-btn:disabled { opacity: 0.45; cursor: not-allowed; }
</style>
