<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import EditorCanvas from './EditorCanvas.svelte';
  import {
    COPY,
    type ChoiceId,
    type Lang,
    type RailSection,
  } from './i18n';
  import { newProject } from './bridge';
  import { formatZoom } from './viewport';
  import type { RendererKind } from './renderer';
  import grassUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-grass.png';
  import gemUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-gem.png';
  import kenneyUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-kenney.png';
  import sparkleUrl from '../../assets-cc0/kenney-match3/sprites/particles/sparkle.png';

  interface Props {
    lang: Lang;
    choice: ChoiceId;
    onToggleLang: () => void;
    onHome: () => void;
  }

  let { lang, choice, onToggleLang, onHome }: Props = $props();
  const t = $derived(COPY[lang].editor);

  interface EditorCanvasApi {
    zoomIn: () => void;
    zoomOut: () => void;
    resetView: () => void;
  }

  const RAIL_SECTIONS = [
    { id: 'scene', icon: 'scene' },
    { id: 'assets', icon: 'assets' },
    { id: 'behaviour', icon: 'behaviour' },
    { id: 'sound', icon: 'sound' },
    { id: 'ai', icon: 'ai' },
  ] as const satisfies ReadonlyArray<{
    id: RailSection;
    icon: 'scene' | 'assets' | 'behaviour' | 'sound' | 'ai';
  }>;

  const SAMPLE_SPRITES = [
    { src: grassUrl, name: 'tile-grass' },
    { src: gemUrl, name: 'tile-gem' },
    { src: kenneyUrl, name: 'tile-kenney' },
    { src: sparkleUrl, name: 'sparkle' },
  ];

  let canvasApi = $state<EditorCanvasApi | null>(null);
  let activePanel = $state<RailSection | null>(null);
  let lastPanel = $state<RailSection>('scene');
  let zoom = $state(1);
  let gridVisible = $state(true);
  let rendererKind = $state<RendererKind>('canvas2d');
  let loadedName = $state('');
  let toast = $state('');
  let toastTimer: ReturnType<typeof setTimeout> | undefined;

  const displayName = $derived(
    loadedName || (choice === 'template' ? t.templateName : t.emptyName),
  );

  $effect(() => {
    if (activePanel && lastPanel !== activePanel) {
      lastPanel = activePanel;
    }
  });

  function showToast(message: string): void {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = '';
    }, 3200);
  }

  function togglePanel(section: RailSection): void {
    activePanel = activePanel === section ? null : section;
  }

  function triggerUndo(): void {
    showToast(t.undoEmpty);
  }

  function triggerRedo(): void {
    showToast(t.redoEmpty);
  }

  function triggerPlay(): void {
    showToast(t.playStub);
  }

  function triggerExport(): void {
    showToast(t.exportStub);
  }

  function triggerSave(): void {
    showToast(t.saveStub);
  }

  function handleKeydown(event: KeyboardEvent): void {
    const mod = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    if (event.key === 'Escape') {
      if (activePanel) {
        activePanel = null;
        event.preventDefault();
      }
      return;
    }
    if (mod && key === 'z') {
      event.preventDefault();
      if (event.shiftKey) triggerRedo();
      else triggerUndo();
      return;
    }
    if (mod && key === 'y') {
      event.preventDefault();
      triggerRedo();
      return;
    }
    if (mod && key === 's') {
      event.preventDefault();
      triggerSave();
      return;
    }
    if (event.key === 'F5') {
      event.preventDefault();
      triggerPlay();
    }
  }

  onMount(() => {
    const chosenName =
      choice === 'template' ? COPY[lang].editor.templateName : COPY[lang].editor.emptyName;
    void newProject(chosenName)
      .then((project) => {
        if (project.name) loadedName = project.name;
      })
      .catch(() => undefined);
    window.addEventListener('keydown', handleKeydown);
    return () => {
      window.removeEventListener('keydown', handleKeydown);
      if (toastTimer) clearTimeout(toastTimer);
    };
  });
</script>

<div class="editor-root" data-lang={lang}>
  <EditorCanvas
    bind:this={canvasApi}
    {lang}
    {gridVisible}
    onZoomChange={(value) => {
      zoom = value;
    }}
    onRendererReady={(kind) => {
      rendererKind = kind;
    }}
  />

  <header class="topbar">
    <div class="topbar-start">
      <button
        type="button"
        class="brand-btn"
        onclick={onHome}
        aria-label={t.backHomeHint}
        title={t.backHomeHint}
        data-testid="back-home"
      >
        <span class="brand-mark"><Icon name="logo" size={22} /></span>
        <span class="brand-word">Pixia</span>
      </button>
      <span class="divider" aria-hidden="true"></span>
      <div class="project-meta">
        <span class="project-label">{t.projectLabel}</span>
        <span class="project-name" data-testid="project-name">{displayName}</span>
      </div>
    </div>

    <div class="topbar-actions">
      <div class="action-group">
        <button
          type="button"
          class="icon-btn"
          onclick={triggerUndo}
          aria-label={t.undo}
          title={t.undo}
          data-testid="undo-btn"
        >
          <span class="mirror"><Icon name="undo" size={18} /></span>
        </button>
        <button
          type="button"
          class="icon-btn"
          onclick={triggerRedo}
          aria-label={t.redo}
          title={t.redo}
          data-testid="redo-btn"
        >
          <span class="mirror"><Icon name="redo" size={18} /></span>
        </button>
      </div>

      <button
        type="button"
        class="play-btn"
        onclick={triggerPlay}
        aria-label={t.play}
        title={t.play}
        data-testid="play-btn"
      >
        <Icon name="play" size={16} />
        <span>{t.play}</span>
      </button>

      <button
        type="button"
        class="ghost-btn"
        onclick={triggerExport}
        aria-label={t.export}
        title={t.export}
        data-testid="export-btn"
      >
        <Icon name="export" size={17} />
        <span>{t.export}</span>
      </button>

      <button
        type="button"
        class="ghost-btn lang-btn"
        onclick={onToggleLang}
        aria-label={COPY[lang].languageLabel}
        title={COPY[lang].languageLabel}
        data-testid="editor-lang-btn"
      >
        <Icon name="globe" size={17} />
        <span>{COPY[lang].langSwitch}</span>
      </button>
    </div>
  </header>

  <nav class="rail" aria-label="Pixia">
    {#each RAIL_SECTIONS as section (section.id)}
      <button
        type="button"
        class="rail-btn {activePanel === section.id ? 'active' : ''}"
        data-section={section.id}
        onclick={() => togglePanel(section.id)}
        aria-label={t.rail[section.id]}
        title={t.rail[section.id]}
        aria-pressed={activePanel === section.id}
      >
        <Icon name={section.icon} size={21} />
        <span class="rail-label">{t.rail[section.id]}</span>
      </button>
    {/each}
  </nav>

  <aside
    class="inspector {activePanel ? 'open' : ''}"
    aria-hidden={activePanel === null}
    aria-label={t.rail[lastPanel]}
    data-testid="inspector"
    inert={activePanel === null}
  >
    <div class="inspector-head">
      <h2>{t.rail[lastPanel]}</h2>
      <button
        type="button"
        class="icon-btn small"
        onclick={() => {
          activePanel = null;
        }}
        aria-label={t.close}
        title={t.close}
        data-testid="inspector-close"
      >
        <Icon name="close" size={16} />
      </button>
    </div>
    <div class="inspector-body">
      <p class="panel-copy">{t.panels[lastPanel]}</p>

      {#if lastPanel === 'scene'}
        <div class="stat-card">
          <span class="stat-label">{t.sceneSizeLabel}</span>
          <span class="stat-value">{t.sceneSizeValue}</span>
        </div>
        <div class="stat-card">
          <span class="stat-label">{t.rendererLabel}</span>
          <span class="stat-value">
            {rendererKind === 'webgl2' ? t.webglLabel : t.canvas2dLabel}
          </span>
        </div>
      {:else if lastPanel === 'assets'}
        <div class="sprite-strip">
          {#each SAMPLE_SPRITES as sprite (sprite.name)}
            <figure class="sprite-chip">
              <img src={sprite.src} alt="" width="40" height="40" />
            </figure>
          {/each}
        </div>
        <p class="panel-note">{t.assetsPreviewNote}</p>
      {:else if lastPanel === 'behaviour'}
        <div class="sentence-preview">
          <Icon name="behaviour" size={18} />
          <span>{t.behaviourPreview}</span>
        </div>
      {:else if lastPanel === 'ai'}
        <div class="ai-preview">
          <span class="ai-orb"><Icon name="ai" size={22} /></span>
        </div>
      {/if}

      <span class="coming-badge">{t.comingSoon}</span>
    </div>
  </aside>

  <footer class="statusbar">
    <div class="strip-group">
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.zoomOut()}
        aria-label={t.zoomOut}
        title={t.zoomOut}
        data-testid="zoom-out"
      >
        <Icon name="minus" size={15} />
      </button>
      <span class="zoom-readout" data-testid="zoom-readout">{formatZoom(zoom)}</span>
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.zoomIn()}
        aria-label={t.zoomIn}
        title={t.zoomIn}
        data-testid="zoom-in"
      >
        <Icon name="plus" size={15} />
      </button>
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.resetView()}
        aria-label={t.resetView}
        title={t.resetView}
        data-testid="zoom-reset"
      >
        <Icon name="reset" size={15} />
      </button>
      <button
        type="button"
        class="strip-toggle {gridVisible ? 'on' : ''}"
        onclick={() => {
          gridVisible = !gridVisible;
        }}
        aria-pressed={gridVisible}
        aria-label={t.grid}
        title={t.grid}
        data-testid="grid-toggle"
      >
        <Icon name="grid" size={15} />
        <span>{t.grid}</span>
      </button>
    </div>

    <div class="strip-group strip-end">
      <span class="status-item">
        <span class="status-dot" aria-hidden="true"></span>
        {t.statusDraft}
      </span>
      <span class="status-item renderer-item" data-testid="renderer-kind">
        {rendererKind === 'webgl2'
          ? `${t.rendererLabel}: ${t.webglLabel}`
          : `${t.rendererLabel}: ${t.canvas2dLabel}`}
      </span>
    </div>
  </footer>

  <div class="toast {toast !== '' ? 'show' : ''}" role="status" aria-live="polite">
    {toast}
  </div>

  <div class="creator"><span dir="rtl">{COPY[lang].creator}</span></div>
</div>

<style>
  .editor-root {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: var(--bg);
  }

  .topbar {
    position: fixed;
    inset-inline: 0;
    top: 0;
    height: 44px;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-inline: 10px 12px;
    background: rgb(29 32 41 / 0.88);
    border-bottom: 1px solid var(--border);
    backdrop-filter: blur(12px);
  }

  .topbar-start,
  .topbar-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .brand-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding-inline: 6px 8px;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text);
    cursor: pointer;
    transition: background var(--dur-hover) ease-out;
  }

  .brand-btn:hover {
    background: var(--surface-2);
  }

  .brand-mark {
    color: var(--accent);
    display: grid;
    place-items: center;
  }

  .brand-word {
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 16px;
    letter-spacing: -0.01em;
  }

  .divider {
    width: 1px;
    height: 20px;
    background: var(--border);
    flex: none;
  }

  .project-meta {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
  }

  .project-label {
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
  }

  .project-name {
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 230px;
  }

  .action-group {
    display: flex;
    align-items: center;
    gap: 2px;
    padding-inline: 2px;
    border-inline-end: 1px solid var(--border);
    margin-inline-end: 4px;
  }

  .icon-btn {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .icon-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .icon-btn.small {
    width: 32px;
    height: 32px;
  }

  .mirror {
    display: grid;
    place-items: center;
  }

  .play-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding-inline: 14px 16px;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--accent);
    color: var(--accent-ink);
    font: inherit;
    font-size: 14px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 0 0 0 rgb(255 176 32 / 0.35);
    animation: play-pulse 2.8s ease-in-out infinite;
    transition:
      transform var(--dur-hover) ease-out,
      filter var(--dur-hover) ease-out;
  }

  .play-btn:hover {
    transform: translateY(-1px);
    filter: brightness(1.05);
  }

  .ghost-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding-inline: 11px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .ghost-btn:hover {
    background: var(--surface-2);
    border-color: var(--muted);
  }

  .lang-btn {
    background: transparent;
  }

  .rail {
    position: fixed;
    top: 44px;
    bottom: 32px;
    inset-inline-end: 0;
    width: 56px;
    z-index: 18;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    padding-block: 8px;
    background: rgb(29 32 41 / 0.9);
    border-inline-start: 1px solid var(--border);
    backdrop-filter: blur(12px);
  }

  .rail-btn {
    position: relative;
    height: 54px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .rail-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .rail-btn.active {
    background: var(--surface-2);
    color: var(--text);
  }

  .rail-btn.active::before {
    content: '';
    position: absolute;
    inset-inline-start: 0;
    top: 12px;
    bottom: 12px;
    width: 2px;
    border-radius: var(--pill);
    background: var(--info);
  }

  .rail-btn[data-section='ai'] {
    color: var(--muted);
  }

  .rail-btn[data-section='ai'].active {
    color: var(--ai);
  }

  .rail-btn[data-section='ai'].active::before {
    background: var(--ai);
  }

  .rail-label {
    font-size: 12px;
    line-height: 1.2;
  }

  .inspector {
    position: fixed;
    top: 44px;
    bottom: 32px;
    inset-inline-end: 56px;
    width: 280px;
    z-index: 15;
    display: flex;
    flex-direction: column;
    background: rgb(29 32 41 / 0.97);
    border-inline-start: 1px solid var(--border);
    box-shadow: var(--shadow-panel);
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    transform: translateX(18px);
    transition:
      opacity var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      transform var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      visibility 0s linear var(--dur-panel);
  }

  .editor-root[data-lang='fa'] .inspector {
    transform: translateX(-18px);
  }

  .inspector.open {
    opacity: 1;
    visibility: visible;
    pointer-events: auto;
    transform: translateX(0);
    transition:
      opacity var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      transform var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      visibility 0s linear 0s;
  }

  .inspector-head {
    height: 48px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-inline: 16px 10px;
    border-bottom: 1px solid var(--border);
  }

  .inspector-head h2 {
    margin: 0;
    font-size: 16px;
    line-height: 1.4;
    font-weight: 700;
  }

  .inspector-body {
    flex: 1;
    overflow: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .panel-copy {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.7;
  }

  .stat-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius-control);
    background: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 13px;
  }

  .stat-label {
    color: var(--muted);
  }

  .stat-value {
    font-weight: 600;
  }

  .sprite-strip {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }

  .sprite-chip {
    margin: 0;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: var(--radius-control);
    background: var(--surface-2);
    border: 1px solid var(--border);
    overflow: hidden;
  }

  .sprite-chip img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    padding: 6px;
  }

  .panel-note {
    margin: -6px 0 0;
    color: var(--muted);
    font-size: 12px;
  }

  .sentence-preview {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px;
    border-radius: var(--radius-card);
    border: 1px dashed rgb(183 140 255 / 0.45);
    background: rgb(183 140 255 / 0.08);
    color: var(--text);
    font-size: 13px;
    line-height: 1.7;
  }

  .sentence-preview :global(.icon) {
    color: var(--ai);
    margin-top: 2px;
  }

  .ai-preview {
    display: grid;
    place-items: center;
    padding: 14px 0 4px;
  }

  .ai-orb {
    width: 56px;
    height: 56px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    color: var(--ai);
    background: radial-gradient(circle at 35% 30%, rgb(183 140 255 / 0.35), rgb(183 140 255 / 0.08));
    border: 1px solid rgb(183 140 255 / 0.4);
  }

  .coming-badge {
    align-self: flex-start;
    padding: 2px 9px;
    border-radius: var(--pill);
    font-size: 12px;
    color: var(--info);
    background: rgb(77 163 255 / 0.12);
    border: 1px solid rgb(77 163 255 / 0.32);
  }

  .statusbar {
    position: fixed;
    inset-inline: 0;
    bottom: 0;
    height: 32px;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-inline: 8px;
    background: rgb(29 32 41 / 0.9);
    border-top: 1px solid var(--border);
    backdrop-filter: blur(12px);
    font-size: 12px;
    color: var(--muted);
  }

  .strip-group {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }

  .strip-end {
    gap: 14px;
    padding-inline-end: 4px;
  }

  .strip-btn {
    width: 28px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .strip-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .zoom-readout {
    min-width: 44px;
    text-align: center;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    font-size: 12px;
  }

  .strip-toggle {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding-inline: 8px;
    margin-inline-start: 6px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .strip-toggle.on {
    color: var(--text);
    background: var(--surface-2);
    border-color: rgb(77 163 255 / 0.45);
  }

  .status-item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--info);
  }

  .renderer-item {
    font-variant-numeric: tabular-nums;
  }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 46px;
    transform: translate(-50%, 10px);
    max-width: min(480px, calc(100vw - 32px));
    padding: 9px 16px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font-size: 13px;
    box-shadow: var(--shadow-panel);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-toast-in) ease-out,
      transform var(--dur-toast-in) ease-out;
    z-index: 30;
  }

  .toast.show {
    opacity: 1;
    transform: translate(-50%, 0);
  }

  .creator {
    position: fixed;
    bottom: 40px;
    inset-inline-end: 68px;
    color: var(--muted);
    opacity: 0.55;
    font-size: 12px;
    pointer-events: none;
    z-index: 2;
  }

  @keyframes play-pulse {
    0%,
    100% {
      box-shadow: 0 0 0 0 rgb(255 176 32 / 0.3);
    }
    50% {
      box-shadow: 0 0 0 6px rgb(255 176 32 / 0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .play-btn {
      animation: none;
    }
  }
</style>
