<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import type { ProjectDto } from './bridge';
  import { assetUrl, loadAssetImages } from './assets';
  import { projectClipResolver } from './audio';
  import { defaultAudioBusSettings, GameAudio } from './gameAudio';
  import Icon from './Icon.svelte';
  import {
    buildAtlasCanvas,
    compileRuntime,
    RuntimeRenderer,
    RuntimeShell,
    type RuntimeStats,
  } from './runtime';

  interface Props {
    lang: Lang;
    project: ProjectDto;
  }

  let { lang, project }: Props = $props();
  const t = $derived(COPY[lang].editor);

  let shellEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let loading = $state(true);
  let ready = $state(false);
  let failed = $state(false);
  let started = $state(false);
  let overlayVisible = $state(false);
  let stats = $state<RuntimeStats | null>(null);
  let rendererKind = $state<'webgl2' | 'canvas2d'>('canvas2d');
  let variableNames = $state<string[]>([]);

  let runToken = 0;
  let cleanupRun: (() => void) | null = null;
  let audioEngine: GameAudio | null = null;

  function formatVariable(value: number | undefined): string {
    if (value === undefined || !Number.isFinite(value)) return '0';
    return Number.isInteger(value) ? String(value) : value.toFixed(1);
  }

  function canFreeze(): boolean {
    const params = new URLSearchParams(window.location.search);
    return (
      params.get('freeze') === '1' ||
      (window as Window & { __PIXIA_FREEZE_RUNTIME__?: boolean }).__PIXIA_FREEZE_RUNTIME__ ===
        true
    );
  }

  function stopMusic(): void {
    audioEngine?.dispose();
    audioEngine = null;
  }

  function writeAudioDebug(audio: GameAudio, wrapper: HTMLDivElement): void {
    const state = audio.debugState();
    wrapper.setAttribute('data-audio-context', state.context);
    wrapper.setAttribute('data-audio-unlocked', state.unlocked ? 'true' : 'false');
    wrapper.setAttribute('data-audio-music', state.music);
    wrapper.setAttribute('data-audio-voices', String(state.voices));
    wrapper.setAttribute('data-audio-emitters', String(state.emitters));
    wrapper.setAttribute(
      'data-audio-buses',
      [state.buses.master, state.buses.music, state.buses.sfx, state.buses.ui]
        .map((value) => value.toFixed(2))
        .join(','),
    );
  }

  let runtimeRef: RuntimeShell | null = null;

  function startGame(): void {
    if (!runtimeRef) return;
    started = true;
    audioEngine?.unlock();
    if (canFreeze()) runtimeRef.renderStill();
    else runtimeRef.start();
  }

  function replay(): void {
    void boot();
  }

  async function boot(): Promise<void> {
    const token = ++runToken;
    cleanupRun?.();
    cleanupRun = null;
    runtimeRef = null;
    stopMusic();
    loading = true;
    ready = false;
    failed = false;
    started = false;
    stats = null;
    const cancelled = (): boolean => token !== runToken;
    try {
      const paths = project.assets.map((asset) => asset.path);
      const images = await loadAssetImages(paths);
      if (cancelled()) return;
      const sizes = project.assets.map((asset) => {
        const url = assetUrl(asset.path);
        const image = url ? images.get(url) : undefined;
        return {
          id: asset.id,
          width: image?.naturalWidth || 128,
          height: image?.naturalHeight || 128,
        };
      });
      const engine = await compileRuntime(project, sizes);
      if (cancelled()) return;
      const atlas = buildAtlasCanvas(engine.data, engine.atlas, images);
      const canvas = canvasEl;
      const wrapper = shellEl;
      if (!canvas || !wrapper) return;
      const params = new URLSearchParams(window.location.search);
      const force2d =
        params.get('renderer') === '2d' || params.get('renderer') === 'canvas2d';
      const renderer = new RuntimeRenderer(canvas, engine.data, atlas, force2d);
      rendererKind = renderer.kind;
      variableNames = engine.data.variables.map((variable) => variable.name);
      const audio = new GameAudio(
        { ...defaultAudioBusSettings(), ...(engine.data.audio ?? {}) },
        projectClipResolver(project.assets),
        () => writeAudioDebug(audio, wrapper),
      );
      audioEngine = audio;
      writeAudioDebug(audio, wrapper);
      const runtime = new RuntimeShell(
        canvas,
        engine,
        renderer,
        (next) => {
          stats = next;
          rendererKind = next.renderer;
          if (next.goalReached) runtime.stop();
        },
        (camera) => {
          wrapper.setAttribute('data-camera-x', camera.x.toFixed(2));
          wrapper.setAttribute('data-camera-y', camera.y.toFixed(2));
          wrapper.setAttribute('data-camera-zoom', camera.zoom.toFixed(3));
          wrapper.setAttribute(
            'data-camera-shake',
            Math.hypot(camera.shakeX, camera.shakeY).toFixed(3),
          );
        },
        audio,
      );
      runtimeRef = runtime;
      const resize = (): void => {
        const rect = wrapper.getBoundingClientRect();
        runtime.resize(
          Math.max(1, rect.width),
          Math.max(1, rect.height),
          window.devicePixelRatio || 1,
        );
      };
      resize();
      const observer = new ResizeObserver(resize);
      observer.observe(wrapper);
      cleanupRun = () => {
        observer.disconnect();
        runtime.dispose();
        runtimeRef = null;
        stopMusic();
      };
      loading = false;
      ready = true;
      runtime.renderStill();
    } catch {
      if (!cancelled()) {
        loading = false;
        failed = true;
      }
    }
  }

  onMount(() => {
    void boot();
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'F9') {
        event.preventDefault();
        overlayVisible = !overlayVisible;
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      runToken += 1;
      window.removeEventListener('keydown', onKey);
      cleanupRun?.();
      cleanupRun = null;
      stopMusic();
    };
  });
</script>

<div
  class="runtime-shell"
  bind:this={shellEl}
  data-testid="runtime-shell"
  data-runtime-ready={ready ? 'true' : 'false'}
  data-runtime-error={failed ? 'true' : 'false'}
  data-runtime-renderer={rendererKind}
  data-started={started ? 'true' : 'false'}
  data-fps={stats ? stats.fps.toFixed(1) : '0'}
  data-frame-ms={stats ? stats.frameMs.toFixed(3) : '0'}
  data-tick-ms={stats ? stats.tickMs.toFixed(3) : '0'}
  data-draw-calls={stats ? String(stats.drawCalls) : '0'}
  data-tick-count={stats ? String(stats.tickCount) : '0'}
  data-tick-hash={stats ? String(stats.tickHash) : '0'}
  data-entity-count={stats ? String(stats.entityCount) : '0'}
  data-player-x={stats ? stats.playerX.toFixed(3) : '0'}
  data-player-y={stats ? stats.playerY.toFixed(3) : '0'}
  data-player-health={stats ? stats.playerHealth.toFixed(1) : '0'}
  data-player-max-health={stats ? stats.playerMaxHealth.toFixed(1) : '0'}
  data-active-scene={stats ? String(stats.activeScene) : '0'}
  data-last-sound={stats ? stats.lastSound : ''}
  data-variables={stats ? stats.variables.join(',') : ''}
  data-goal={stats ? String(stats.goalReached) : 'false'}
  data-sound-serial={stats ? String(stats.soundSerial) : '0'}
  data-overlay={overlayVisible ? 'true' : 'false'}
>
  <canvas class="runtime-canvas" bind:this={canvasEl}></canvas>

  {#if loading}
    <div class="runtime-loading" role="status" aria-live="polite" data-testid="runtime-loading">
      <div class="loading-card">
        <span class="loading-mark">Pixia</span>
        <span class="loading-text">{t.runtimeLoading}</span>
        <span class="loading-track" aria-hidden="true"><span class="loading-bar"></span></span>
      </div>
    </div>
  {:else if failed}
    <div class="runtime-loading" role="alert" data-testid="runtime-error">
      <div class="loading-card error">
        <span class="loading-text">{t.runtimeError}</span>
      </div>
    </div>
  {/if}

  {#if ready && !started}
    <div class="runtime-screen start-screen" data-testid="runtime-start-screen">
      <div class="screen-card" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
        <span class="screen-mark"><Icon name="logo" size={26} /> Pixia</span>
        <h2>{t.templateName}</h2>
        <p>{t.runtimeStartSubtitle}</p>
        <p class="audio-start-hint" data-testid="audio-start-hint">{t.runtimeStartHint}</p>
        <button
          type="button"
          class="screen-btn"
          data-testid="runtime-start"
          onclick={startGame}
        >
          <Icon name="play" size={18} />
          <span>{t.runtimeStart}</span>
        </button>
        <p class="screen-controls">{t.runtimeControls}</p>
      </div>
    </div>
  {/if}

  {#if ready && started}
    {#if variableNames.length > 0 || (stats?.playerMaxHealth ?? 0) > 0 || stats?.goalReached}
      <div class="runtime-hud" data-testid="runtime-hud" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
        {#if (stats?.playerMaxHealth ?? 0) > 0}
          <span class="hud-hearts" data-testid="hud-hearts">
            {#each Array(Math.max(0, Math.round(stats?.playerMaxHealth ?? 0))) as _, index (index)}
              <span class="hud-heart {index < Math.ceil(stats?.playerHealth ?? 0) ? 'on' : ''}">
                <Icon name="heart" size={17} />
              </span>
            {/each}
          </span>
        {/if}
        {#each variableNames as name, index (index)}
          <span class="hud-chip" data-testid="hud-var-{index}">
            {#if name === 'coins'}
              <span class="hud-coin"><Icon name="coin" size={16} /></span>
            {/if}
            <span class="hud-name">{name === 'coins' ? t.hudCoins : name}</span>
            <strong>{formatVariable(stats?.variables[index])}</strong>
          </span>
        {/each}
        {#if stats?.goalReached}
          <span class="hud-chip goal" data-testid="hud-goal">{t.runtimeGoal}</span>
        {/if}
      </div>
    {/if}
    <div class="runtime-hint" dir={lang === 'fa' ? 'rtl' : 'ltr'}>{t.runtimeHint}</div>
  {/if}

  {#if ready && started && stats?.goalReached}
    <div class="runtime-screen win-screen" data-testid="runtime-win">
      <div class="screen-card win-card" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
        <span class="screen-mark win-mark"><Icon name="sparkle" size={24} /> Pixia</span>
        <h2>{t.runtimeWinTitle}</h2>
        <p>{t.runtimeWinSubtitle}</p>
        <span class="win-coins" data-testid="runtime-win-coins">
          <Icon name="coin" size={18} />
          <strong>{formatVariable(stats?.variables[0])}</strong>
          <span>{t.hudCoins}</span>
        </span>
        <button
          type="button"
          class="screen-btn"
          data-testid="runtime-replay"
          onclick={replay}
        >
          <Icon name="reset" size={18} />
          <span>{t.runtimeReplay}</span>
        </button>
      </div>
    </div>
  {/if}

  {#if ready}
    <div
      class="runtime-overlay {overlayVisible ? 'show' : ''}"
      data-testid="runtime-overlay"
      dir="ltr"
      aria-hidden={!overlayVisible}
    >
      <span class="overlay-title">{t.runtimeOverlayTitle}</span>
      <span class="overlay-row">
        <span>{t.fpsLabel}</span>
        <strong>{stats ? stats.fps.toFixed(1) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.tickMsLabel}</span>
        <strong>{stats ? stats.tickMs.toFixed(3) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.drawCallsLabel}</span>
        <strong>{stats ? stats.drawCalls : 0}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.tickLabel}</span>
        <strong>{stats ? stats.tickCount : 0}</strong>
      </span>
      <span class="overlay-row">
        <span>hash</span>
        <strong>{stats ? (stats.tickHash >>> 0).toString(16) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>renderer</span>
        <strong data-testid="runtime-renderer">{rendererKind}</strong>
      </span>
    </div>
  {/if}
</div>

<style>
  .runtime-shell {
    position: fixed;
    inset: 0;
    z-index: 5;
    background: #0c0e14;
    overflow: hidden;
    user-select: none;
  }

  .runtime-canvas {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .runtime-loading {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background:
      radial-gradient(circle at 50% 42%, rgb(77 163 255 / 0.12), transparent 55%),
      #0c0e14;
    z-index: 2;
  }

  .loading-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 22px 28px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: rgb(29 32 41 / 0.92);
    box-shadow: var(--shadow-panel);
  }

  .loading-mark {
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 20px;
    color: var(--accent);
    letter-spacing: -0.02em;
  }

  .loading-text {
    font-size: 13px;
    color: var(--text);
  }

  .loading-track {
    width: 190px;
    height: 5px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }

  .loading-bar {
    display: block;
    width: 42%;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--info), var(--accent));
    animation: loading-slide 1.1s ease-in-out infinite;
  }

  @keyframes loading-slide {
    0% {
      transform: translateX(-110%);
    }
    100% {
      transform: translateX(260%);
    }
  }

  .runtime-hud {
    position: absolute;
    top: 54px;
    inset-inline-end: 12px;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 8px;
    pointer-events: none;
  }

  .hud-chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.82);
    color: var(--muted);
    font-size: 12px;
  }

  .hud-chip strong {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .hud-chip.goal {
    border-color: rgb(62 207 110 / 0.55);
    color: var(--good);
    font-weight: 700;
  }

  .runtime-hint {
    position: absolute;
    left: 50%;
    bottom: 44px;
    transform: translateX(-50%);
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.78);
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    pointer-events: none;
    z-index: 3;
    max-width: calc(100vw - 32px);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .runtime-overlay {
    position: absolute;
    top: 54px;
    inset-inline-start: 12px;
    z-index: 4;
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.88);
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    opacity: 0;
    pointer-events: none;
    transition: opacity 140ms ease-out;
  }

  .runtime-overlay.show {
    opacity: 1;
  }

  .overlay-title {
    color: var(--accent);
    font-weight: 700;
    margin-bottom: 2px;
  }

  .overlay-row {
    display: flex;
    justify-content: space-between;
    gap: 18px;
  }

  .overlay-row strong {
    color: var(--text);
    font-weight: 600;
  }

  @media (prefers-reduced-motion: reduce) {
    .loading-bar {
      animation: none;
    }
    .runtime-overlay {
      transition: none;
    }
  }

  .runtime-screen {
    position: absolute;
    inset: 0;
    z-index: 6;
    display: grid;
    place-items: center;
    background:
      radial-gradient(circle at 50% 38%, rgb(77 163 255 / 0.18), transparent 58%),
      rgb(8 10 16 / 0.72);
    backdrop-filter: blur(3px);
  }

  .screen-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    width: min(440px, calc(100vw - 48px));
    padding: 28px 32px;
    border-radius: 20px;
    border: 1px solid var(--border);
    background: rgb(29 32 41 / 0.94);
    box-shadow: var(--shadow-panel);
    text-align: center;
    animation: screen-card-in 220ms ease-out both;
  }

  @keyframes screen-card-in {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .screen-mark {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--accent);
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 14px;
    letter-spacing: 0.02em;
  }

  .screen-card h2 {
    margin: 2px 0 0;
    font-size: 28px;
    line-height: 1.3;
  }

  .screen-card p {
    margin: 0;
    color: var(--muted);
    font-size: 14px;
    line-height: 1.8;
  }

  .screen-controls {
    font-size: 12px !important;
    color: var(--muted);
  }

  .screen-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
    padding: 10px 22px;
    border-radius: var(--pill);
    border: 1px solid rgb(77 163 255 / 0.75);
    background: linear-gradient(180deg, #5cb0ff, #3d86e0);
    color: #07111f;
    font: inherit;
    font-size: 15px;
    font-weight: 800;
    cursor: pointer;
    transition:
      transform var(--dur-hover) ease-out,
      filter var(--dur-hover) ease-out;
  }

  .screen-btn:hover {
    transform: translateY(-1px);
    filter: brightness(1.06);
  }

  .win-screen {
    background:
      radial-gradient(circle at 50% 36%, rgb(62 207 110 / 0.2), transparent 58%),
      #0c0e14;
    backdrop-filter: none;
  }

  .win-card {
    border-color: rgb(62 207 110 / 0.55);
  }

  .win-mark {
    color: var(--good);
  }

  .win-coins {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 12px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--warn, #ffb020);
    font-size: 13px;
  }

  .win-coins strong {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .hud-hearts {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 6px 10px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.82);
  }

  .hud-heart {
    color: var(--muted);
    opacity: 0.35;
  }

  .hud-heart.on {
    color: #ff5d7a;
    opacity: 1;
  }

  .hud-heart.on :global(svg) {
    fill: currentColor;
  }

  .hud-coin {
    color: #ffb020;
    display: inline-flex;
  }

  @media (prefers-reduced-motion: reduce) {
    .screen-card {
      animation: none;
    }
    .screen-btn {
      transition: none;
    }
  }

  .audio-start-hint {
    margin: -2px 0 10px;
    font-size: 12px;
    font-weight: 700;
    color: #8fe3ff;
    letter-spacing: 0.01em;
  }
</style>
