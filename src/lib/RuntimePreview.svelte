<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import type { ProjectDto } from './bridge';
  import { assetUrl, loadAssetImages } from './assets';
  import { projectClipResolver } from './audio';
  import { defaultAudioBusSettings, GameAudio } from './gameAudio';
  import { GameUiController, type UiCopy } from './gameUi';
  import {
    buildAtlasCanvas,
    compileRuntime,
    RuntimeRenderer,
    RuntimeShell,
    type RuntimeStats,
  } from './runtime';
  import type { ScriptError, ScriptLog } from './scriptRuntime';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onToggleLang?: () => void;
  }

  let { lang, project, onToggleLang = undefined }: Props = $props();
  const t = $derived(COPY[lang].editor);

  let shellEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let minimapEl = $state<HTMLCanvasElement | null>(null);
  let loading = $state(true);
  let ready = $state(false);
  let failed = $state(false);
  let started = $state(false);
  let overlayVisible = $state(false);
  let stats = $state<RuntimeStats | null>(null);
  let rendererKind = $state<'webgl2' | 'canvas2d'>('canvas2d');

  let runToken = 0;
  let cleanupRun: (() => void) | null = null;
  let freezeResumeTimer: number | null = null;
  let audioEngine: GameAudio | null = null;
  let uiController: GameUiController | null = null;
  let uiMasterVolume = 1;
  let watchOpen = $state(false);
  let watchRows = $state<Array<{ index: number; name: string; type: string; text: string }>>([]);
  let scriptError = $state<ScriptError | null>(null);
  let scriptLogs = $state<ScriptLog[]>([]);

  function buildUiCopy(): UiCopy {
    const e = COPY[lang].editor;
    return {
      projectName: e.templateName,
      start: e.runtimeStart,
      startSubtitle: e.runtimeStartSubtitle,
      startHint: e.runtimeStartHint,
      controls: e.runtimeControls,
      coins: e.hudCoins,
      hearts: '',
      timer: '',
      winTitle: e.runtimeWinTitle,
      winSubtitle: e.runtimeWinSubtitle,
      replay: e.runtimeReplay,
      goal: e.runtimeGoal,
      language: COPY[lang].languageLabel,
      settings: lang === 'fa' ? 'تنظیمات' : 'Settings',
      back: lang === 'fa' ? 'برگشت' : 'Back',
      resume: lang === 'fa' ? 'ادامه' : 'Resume',
      restart: lang === 'fa' ? 'از اول' : 'Restart',
      pauseTitle: lang === 'fa' ? 'مکث' : 'Paused',
      loseTitle: lang === 'fa' ? 'باختی!' : 'Game over',
      mainMenu: lang === 'fa' ? 'منوی اصلی' : 'Main menu',
      volumeUp: lang === 'fa' ? 'صدای بیشتر' : 'Volume up',
      volumeDown: lang === 'fa' ? 'صدای کمتر' : 'Volume down',
    };
  }

  function stopUi(): void {
    uiController?.dispose();
    uiController = null;
  }

  function stopFreezeResume(): void {
    if (freezeResumeTimer !== null) {
      window.clearInterval(freezeResumeTimer);
      freezeResumeTimer = null;
    }
  }

  function canFreeze(): boolean {
    const params = new URLSearchParams(window.location.search);
    return (
      params.get('freeze') === '1' ||
      (window as Window & { __PIXIA_FREEZE_RUNTIME__?: boolean }).__PIXIA_FREEZE_RUNTIME__ ===
        true
    );
  }

  function refreshWatch(): void {
    if (!watchOpen || !runtimeRef) return;
    try {
      const parsed = JSON.parse(runtimeRef.variablesJson()) as {
        variables?: Array<{ index: number; name: string; type: string; text: string }>;
      };
      watchRows = parsed.variables ?? [];
    } catch {
      watchRows = [];
    }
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
  let drawMinimap: (next: RuntimeStats) => void = () => undefined;

  function startGame(): void {
    if (!runtimeRef) return;
    started = true;
    audioEngine?.unlock();
    stopFreezeResume();
    if (canFreeze()) {
      const params = new URLSearchParams(window.location.search);
      const freezeTicks = Number(
        params.get('freezeTicks') ??
          (window as Window & { __PIXIA_FREEZE_TICKS__?: number }).__PIXIA_FREEZE_TICKS__ ??
          0,
      );
      if (Number.isFinite(freezeTicks) && freezeTicks > 0) {
        runtimeRef.stepStill(freezeTicks);
      } else {
        runtimeRef.renderStill();
      }
      freezeResumeTimer = window.setInterval(() => {
        if (!canFreeze()) {
          stopFreezeResume();
          if (started) runtimeRef?.start();
        }
      }, 50);
    } else {
      runtimeRef.start();
    }
    uiController?.setPhase('play');
  }

  function replay(): void {
    void boot();
  }

  async function boot(): Promise<void> {
    const token = ++runToken;
    cleanupRun?.();
    cleanupRun = null;
    stopFreezeResume();
    runtimeRef = null;
    stopUi();
    stopMusic();
    loading = true;
    ready = false;
    failed = false;
    started = false;
    stats = null;
    scriptError = null;
    scriptLogs = [];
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
      const params = new URLSearchParams(window.location.search);
      const seedVariable = project.variables.find((variable) => variable.name === 'seed');
      const templateSeed =
        seedVariable && seedVariable.value.type === 'number' ? seedVariable.value.value : 0;
      const querySeed = Number(params.get('seed') ?? '');
      const runSeed =
        Number.isFinite(querySeed) && querySeed > 0
          ? Math.floor(querySeed) % 16_777_216
          : templateSeed > 0
            ? Math.floor(templateSeed) % 16_777_216
            : undefined;
      const engine = await compileRuntime(project, sizes, runSeed);
      if (cancelled()) return;
      const bestIndex = project.variables.findIndex((variable) => variable.name === 'best');
      const bestKey = `pixia.runner.best.${project.name}`;
      let lastBest = 0;
      if (bestIndex >= 0) {
        try {
          const stored = Number(window.localStorage.getItem(bestKey) ?? '0');
          if (Number.isFinite(stored) && stored > 0) {
            engine.setVariable(bestIndex, stored);
          }
          lastBest = Number.isFinite(stored) && stored > 0 ? stored : 0;
        } catch {
          lastBest = 0;
        }
      }
      const atlas = buildAtlasCanvas(engine.data, engine.atlas, images);
      const canvas = canvasEl;
      const wrapper = shellEl;
      if (!canvas || !wrapper) return;
      const force2d =
        params.get('renderer') === '2d' || params.get('renderer') === 'canvas2d';
      const renderer = new RuntimeRenderer(canvas, engine.data, atlas, force2d);
      rendererKind = renderer.kind;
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
          drawMinimap(next);
          if (bestIndex >= 0 && Number.isFinite(next.variables[bestIndex])) {
            const bestNow = next.variables[bestIndex] ?? 0;
            if (bestNow > lastBest + 0.001) {
              lastBest = bestNow;
              try {
                window.localStorage.setItem(bestKey, String(Math.floor(bestNow * 100) / 100));
              } catch {
                // Persistence is best-effort (private mode / quota).
              }
            }
          }
          uiController?.refresh();
          if (watchOpen) refreshWatch();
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
        {
          onScriptError: (error) => {
            if (cancelled()) return;
            scriptError = error;
            wrapper.setAttribute('data-script-error', 'true');
            wrapper.setAttribute(
              'data-script-error-line',
              error.line ? String(error.line) : '',
            );
          },
          onScriptLogs: (logs) => {
            if (cancelled()) return;
            scriptLogs = [...scriptLogs, ...logs].slice(-50);
          },
        },
      );
      runtimeRef = runtime;
      drawMinimap = (next: RuntimeStats): void => {
        const minimap = minimapEl;
        if (!minimap) return;
        const scene = engine.data.scenes[next.activeScene];
        if (!started || !scene?.showMinimap || !scene.rooms?.length) {
          minimap.style.display = 'none';
          return;
        }
        minimap.style.display = 'block';
        const c = minimap.getContext('2d');
        if (!c) return;
        const w = minimap.width;
        const h = minimap.height;
        c.clearRect(0, 0, w, h);
        c.fillStyle = 'rgba(12,14,20,0.82)';
        c.fillRect(0, 0, w, h);
        const pad = 8;
        const scale = Math.min((w - pad * 2) / scene.width, (h - pad * 2) / scene.height);
        const ox = (w - scene.width * scale) / 2;
        const oy = (h - scene.height * scale) / 2;
        let activeName = '';
        for (const room of scene.rooms) {
          const rx = ox + room.x * scale;
          const ry = oy + room.y * scale;
          const rw = room.width * scale;
          const rh = room.height * scale;
          const active =
            next.playerX >= room.x &&
            next.playerX <= room.x + room.width &&
            next.playerY >= room.y &&
            next.playerY <= room.y + room.height;
          if (active) activeName = room.name;
          c.fillStyle = active ? 'rgba(77,163,255,0.36)' : 'rgba(77,163,255,0.14)';
          c.strokeStyle = active ? '#7cc0ff' : '#4da3ff';
          c.lineWidth = 1.5;
          c.fillRect(rx, ry, rw, rh);
          c.strokeRect(rx + 0.75, ry + 0.75, rw - 1.5, rh - 1.5);
        }
        c.fillStyle = '#ffd24a';
        c.beginPath();
        c.arc(
          ox + Math.max(0, Math.min(scene.width, next.playerX)) * scale,
          oy + Math.max(0, Math.min(scene.height, next.playerY)) * scale,
          3.4,
          0,
          Math.PI * 2,
        );
        c.fill();
        minimap.setAttribute('data-minimap-rooms', String(scene.rooms.length));
        minimap.setAttribute('data-minimap-active-room', activeName);
        minimap.setAttribute('data-minimap-visible', 'true');
      };
      uiMasterVolume = engine.data.audio?.masterVolume ?? 1;
      const bakedAssets = engine.data.assets.map((asset) => ({
        id: asset.id,
        name: asset.name,
        kind: asset.frames > 0 ? ('sprite' as const) : ('sprite' as const),
        path: asset.path,
        source: asset.source,
        licence: asset.licence,
        frames: asset.frames,
      }));
      uiController = new GameUiController(
        wrapper,
        engine.data.uiScreens ?? [],
        project.assets,
        { nextId: project.nextId, assets: project.assets },
        {
          getLang: () => lang,
          getCopy: () => buildUiCopy(),
          getBindings: () => runtime.uiBindings(),
          engineAction: (widgetId) => runtime.uiAction(widgetId),
          onMenuStart: () => startGame(),
          onReplay: () => replay(),
          onGoMenu: () => replay(),
          onToggleLanguage: () => {
            onToggleLang?.();
          },
          onAdjustVolume: (delta) => {
            uiMasterVolume = Math.max(0, Math.min(1, uiMasterVolume + delta));
            audioEngine?.updateSettings({
              ...defaultAudioBusSettings(),
              ...(engine.data.audio ?? {}),
              masterVolume: uiMasterVolume,
            });
          },
          resolveImage: (assetId) => {
            const asset = project.assets.find((item) => item.id === assetId);
            return asset ? assetUrl(asset.path) : undefined;
          },
          variableIds: engine.data.variables.map((variable) => variable.id),
          resolveVariableIndex: (variableId) =>
            engine.data.variables.findIndex((variable) => variable.id === variableId) >= 0
              ? engine.data.variables.findIndex((variable) => variable.id === variableId)
              : variableId,
        },
      );
      void bakedAssets;
      uiController.setLanguage(lang);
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
        stopFreezeResume();
        runtime.dispose();
        runtimeRef = null;
        stopUi();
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
      } else if (event.key === 'F8') {
        event.preventDefault();
        watchOpen = !watchOpen;
        if (watchOpen) refreshWatch();
      } else if ((event.key === 'p' || event.key === 'P') && started && ready && runtimeRef) {
        event.preventDefault();
        runtimeRef.togglePause();
        uiController?.refresh();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      runToken += 1;
      window.removeEventListener('keydown', onKey);
      cleanupRun?.();
      cleanupRun = null;
      stopUi();
      stopMusic();
    };
  });

  $effect(() => {
    const currentLang = lang;
    uiController?.setLanguage(currentLang);
  });

  $effect(() => {
    const phase = started ? 'play' : 'menu';
    uiController?.setPhase(phase);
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
  data-shooter-bullets={stats ? String(stats.shooterBullets) : '0'}
  data-shooter-wave={stats ? String(stats.shooterWave) : '0'}
  data-shooter-boss-phase={stats ? String(stats.shooterBossPhase) : '0'}
  data-ai-count={stats ? String(stats.aiCount) : '0'}
  data-ai-x={stats ? stats.aiX.toFixed(3) : '0'}
  data-ai-y={stats ? stats.aiY.toFixed(3) : '0'}
  data-boss-phase={stats ? String(stats.bossPhase) : '0'}
  data-particle-count={stats ? String(stats.particleCount) : '0'}
  data-hit-stop={stats ? String(stats.hitStop) : '0'}
  data-sound-serial={stats ? String(stats.soundSerial) : '0'}
  data-overlay={overlayVisible ? 'true' : 'false'}
  data-script-error={scriptError ? 'true' : 'false'}
  data-script-error-line={scriptError?.line ? String(scriptError.line) : ''}
>
  <canvas class="runtime-canvas" bind:this={canvasEl}></canvas>
  {#if started && ready}
    <canvas
      class="runtime-minimap"
      data-testid="runtime-minimap"
      width="144"
      height="94"
      aria-hidden="true"
      bind:this={minimapEl}
    ></canvas>
  {/if}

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

  {#if scriptLogs.length > 0}
    <div class="runtime-console" data-testid="runtime-console" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="console-head">
        <strong>{t.runtimeConsoleTitle}</strong>
        <button
          type="button"
          data-testid="runtime-console-clear"
          onclick={() => {
            scriptLogs = [];
          }}
        >
          {t.runtimeConsoleClear}
        </button>
      </div>
      {#each scriptLogs as entry, index (index)}
        <div class="console-line level-{entry.level}">
          <span class="console-tick">{entry.tick}</span>
          <span class="console-msg">{entry.message}</span>
        </div>
      {/each}
    </div>
  {/if}

  {#if scriptError}
    <div
      class="runtime-script-error"
      data-testid="runtime-script-error"
      role="alert"
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
    >
      <div class="script-error-card">
        <span class="script-error-mark">Pixia</span>
        <strong>{t.runtimeScriptErrorTitle}</strong>
        {#if scriptError.behaviourName}
          <span class="script-error-where">{scriptError.behaviourName}</span>
        {/if}
        <code class="script-error-message">{scriptError.message}</code>
        {#if scriptError.line}
          <span class="script-error-line" data-testid="runtime-script-error-line">
            {t.runtimeScriptLine} {scriptError.line}:{scriptError.column ?? 1}
          </span>
        {/if}
        <p>{t.runtimeScriptErrorHint}</p>
        <button
          type="button"
          class="script-error-close"
          data-testid="script-error-close"
          onclick={() => {
            scriptError = null;
          }}
        >
          {lang === 'fa' ? 'باشه' : 'OK'}
        </button>
      </div>
    </div>
  {/if}

  {#if ready && watchOpen}
    <div class="runtime-watch" data-testid="runtime-watch" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="watch-head">
        <strong>{t.runtimeWatchTitle}</strong>
        <span>{t.runtimeWatchHint}</span>
      </div>
      {#if watchRows.length === 0}
        <p class="watch-empty">—</p>
      {:else}
        {#each watchRows as row (row.index)}
          <div class="watch-row" data-testid="watch-var-{row.index}">
            <span class="watch-name">{row.name}</span>
            <em>{row.type}</em>
            <strong>{row.text}</strong>
          </div>
        {/each}
      {/if}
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

  .runtime-minimap {
    position: absolute;
    bottom: 34px;
    inset-inline-end: 14px;
    z-index: 4;
    display: none;
    width: 144px;
    height: 94px;
    border: 1px solid rgb(255 255 255 / 0.16);
    border-radius: 10px;
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.4);
    pointer-events: none;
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


  .runtime-watch {
    position: absolute;
    top: 54px;
    inset-inline-end: 12px;
    z-index: 5;
    display: grid;
    gap: 4px;
    min-width: 190px;
    max-width: 300px;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.92);
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .watch-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 2px;
  }
  .watch-head strong {
    color: var(--accent);
  }
  .watch-head span {
    font-size: 10px;
  }
  .watch-row {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 6px;
    align-items: baseline;
  }
  .watch-name {
    color: var(--text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .watch-row em {
    font-style: normal;
    font-size: 10px;
    color: var(--muted);
  }
  .watch-row strong {
    color: #8fe3ff;
    max-width: 120px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .watch-empty {
    margin: 0;
    text-align: center;
  }
  .runtime-console {
    position: absolute;
    left: 12px;
    bottom: 12px;
    z-index: 6;
    display: grid;
    gap: 2px;
    width: min(360px, 46%);
    max-height: 170px;
    overflow: auto;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(14 16 22 / 0.9);
    color: var(--muted);
    font-size: 11px;
    direction: ltr;
    text-align: left;
  }
  .console-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: var(--accent);
    margin-bottom: 2px;
  }
  .console-head button {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    border-radius: 6px;
    font: inherit;
    padding: 1px 7px;
    cursor: pointer;
  }
  .console-line {
    display: grid;
    grid-template-columns: 34px 1fr;
    gap: 6px;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  }
  .console-tick {
    color: #6f7686;
    text-align: right;
  }
  .console-line.level-warn .console-msg {
    color: #ffd479;
  }
  .console-line.level-error .console-msg {
    color: #ff8f8f;
  }
  .runtime-script-error {
    position: absolute;
    inset: 0;
    z-index: 20;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgb(8 10 14 / 0.72);
    backdrop-filter: blur(3px);
  }
  .script-error-card {
    display: grid;
    gap: 8px;
    max-width: 440px;
    padding: 18px 20px;
    border-radius: 14px;
    border: 1px solid rgb(255 110 110 / 0.55);
    background: #171a22;
    color: var(--text, #e9ecf5);
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.45);
    font-size: 13px;
  }
  .script-error-mark {
    color: #ff7b7b;
    font-weight: 700;
    font-size: 11px;
    letter-spacing: 0.05em;
  }
  .script-error-where {
    color: var(--muted, #98a0b3);
    font-size: 12px;
  }
  .script-error-message {
    display: block;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgb(255 110 110 / 0.1);
    color: #ffb3b3;
    white-space: pre-wrap;
    word-break: break-word;
    direction: ltr;
    text-align: left;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  }
  .script-error-line {
    color: #ffd479;
    font-weight: 600;
  }
  .script-error-card p {
    margin: 0;
    color: var(--muted, #98a0b3);
    line-height: 1.6;
  }
  .script-error-close {
    justify-self: end;
    border: 1px solid var(--border, #2c3040);
    background: var(--accent, #ffd166);
    color: #171a22;
    font-weight: 700;
    border-radius: 8px;
    padding: 6px 14px;
    cursor: pointer;
  }
</style>
