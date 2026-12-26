<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import type { ProjectDto } from './bridge';
  import { assetUrl, loadAssetImages } from './assets';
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
  let overlayVisible = $state(false);
  let stats = $state<RuntimeStats | null>(null);
  let rendererKind = $state<'webgl2' | 'canvas2d'>('canvas2d');

  onMount(() => {
    let cancelled = false;
    let runtime: RuntimeShell | null = null;
    let observer: ResizeObserver | null = null;

    const boot = async (): Promise<void> => {
      try {
        const paths = project.assets.map((asset) => asset.path);
        const images = await loadAssetImages(paths);
        if (cancelled) return;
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
        if (cancelled) return;
        const atlas = buildAtlasCanvas(engine.data, engine.atlas, images);
        const canvas = canvasEl;
        const wrapper = shellEl;
        if (!canvas || !wrapper) return;
        const params = new URLSearchParams(window.location.search);
        const force2d =
          params.get('renderer') === '2d' || params.get('renderer') === 'canvas2d';
        const renderer = new RuntimeRenderer(canvas, engine.data, atlas, force2d);
        rendererKind = renderer.kind;
        runtime = new RuntimeShell(canvas, engine, renderer, (next) => {
          stats = next;
          rendererKind = next.renderer;
        });
        const resize = (): void => {
          const rect = wrapper.getBoundingClientRect();
          runtime?.resize(
            Math.max(1, rect.width),
            Math.max(1, rect.height),
            window.devicePixelRatio || 1,
          );
        };
        resize();
        observer = new ResizeObserver(resize);
        observer.observe(wrapper);
        loading = false;
        ready = true;
        const freeze =
          params.get('freeze') === '1' ||
          (window as Window & { __PIXIA_FREEZE_RUNTIME__?: boolean })
            .__PIXIA_FREEZE_RUNTIME__ === true;
        if (freeze) runtime.renderStill();
        else runtime.start();
      } catch {
        if (!cancelled) {
          loading = false;
          failed = true;
        }
      }
    };
    void boot();

    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'F9') {
        event.preventDefault();
        overlayVisible = !overlayVisible;
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      cancelled = true;
      window.removeEventListener('keydown', onKey);
      observer?.disconnect();
      runtime?.dispose();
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
  data-fps={stats ? stats.fps.toFixed(1) : '0'}
  data-frame-ms={stats ? stats.frameMs.toFixed(3) : '0'}
  data-tick-ms={stats ? stats.tickMs.toFixed(3) : '0'}
  data-draw-calls={stats ? String(stats.drawCalls) : '0'}
  data-tick-count={stats ? String(stats.tickCount) : '0'}
  data-tick-hash={stats ? String(stats.tickHash) : '0'}
  data-entity-count={stats ? String(stats.entityCount) : '0'}
  data-player-x={stats ? stats.playerX.toFixed(3) : '0'}
  data-player-y={stats ? stats.playerY.toFixed(3) : '0'}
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

  {#if ready}
    <div class="runtime-hint" dir={lang === 'fa' ? 'rtl' : 'ltr'}>{t.runtimeHint}</div>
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
</style>
