<script lang="ts">
  import { onDestroy } from 'svelte';
  import { COPY, type Lang, type ParticlePresetId, type WeatherKindId } from './i18n';
  import type {
    CommandDto,
    ComponentDto,
    EntityDto,
    ParticleEmitterDto,
    ProjectDto,
    WeatherSettingsDto,
  } from './bridge';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    activeSceneId: number | null;
    selectedEntityId: number | null;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, activeSceneId, selectedEntityId, onApply }: Props = $props();
  const copy = $derived(COPY[lang].editor.effectsUi);
  const PRESETS: readonly ParticlePresetId[] = [
    'explosion',
    'sparkle',
    'dust',
    'rain',
    'snow',
    'fireflies',
  ];
  const WEATHER: readonly WeatherKindId[] = ['none', 'rain', 'snow', 'fireflies'];

  const activeScene = $derived(project.scenes.find((scene) => scene.id === activeSceneId) ?? null);
  const selected = $derived<EntityDto | null>(
    activeScene?.entities.find((entity) => entity.id === selectedEntityId) ?? null,
  );

  function findEmitter(entity: EntityDto | null): ParticleEmitterDto | null {
    const component = entity?.components.find((item) => item.type === 'particleEmitter');
    return component && component.type === 'particleEmitter' ? component : null;
  }

  const emitter = $derived(findEmitter(selected));
  const weather = $derived<WeatherSettingsDto>(
    activeScene?.weather ?? { kind: 'none', intensity: 0.6, wind: 0 },
  );

  let previewPreset = $state<ParticlePresetId>('explosion');
  let previewLow = $state(false);
  let stress = $state(false);
  let previewFps = $state(0);
  let previewWorkMs = $state(0);
  let previewCount = $state(0);
  let canvasEl = $state<HTMLCanvasElement | null>(null);

  const MAX_PREVIEW = 2000;
  const px = new Float32Array(MAX_PREVIEW);
  const py = new Float32Array(MAX_PREVIEW);
  const pvx = new Float32Array(MAX_PREVIEW);
  const pvy = new Float32Array(MAX_PREVIEW);
  const plife = new Float32Array(MAX_PREVIEW);
  const pmax = new Float32Array(MAX_PREVIEW);
  const psize = new Float32Array(MAX_PREVIEW);
  const pr = new Float32Array(MAX_PREVIEW);
  const pg = new Float32Array(MAX_PREVIEW);
  const pb = new Float32Array(MAX_PREVIEW);
  let alive = 0;
  let cursor = 0;
  let rngState = 0x1234567;
  let raf = 0;
  let lastTime = 0;
  let fpsAccum = 0;
  let fpsFrames = 0;
  let workAccum = 0;
  let spawnAccum = 0;

  function rnd(): number {
    rngState = (rngState * 1664525 + 1013904223) >>> 0;
    return rngState / 4294967296;
  }

  function palette(preset: ParticlePresetId): [number, number, number] {
    switch (preset) {
      case 'explosion':
        return [1, 0.58, 0.2];
      case 'sparkle':
        return [1, 0.82, 0.36];
      case 'dust':
        return [0.78, 0.82, 0.9];
      case 'rain':
        return [0.48, 0.72, 1];
      case 'snow':
        return [0.95, 0.98, 1];
      case 'fireflies':
        return [0.72, 1, 0.45];
    }
  }

  function addParticle(
    x: number,
    y: number,
    vx: number,
    vy: number,
    life: number,
    size: number,
    color: [number, number, number],
  ): void {
    const i = cursor;
    cursor = (cursor + 1) % MAX_PREVIEW;
    px[i] = x;
    py[i] = y;
    pvx[i] = vx;
    pvy[i] = vy;
    plife[i] = life;
    pmax[i] = life;
    psize[i] = size;
    pr[i] = color[0];
    pg[i] = color[1];
    pb[i] = color[2];
    if (alive < MAX_PREVIEW) alive += 1;
  }

  function seedPreview(preset: ParticlePresetId, lowMode: boolean, stressMode: boolean): void {
    alive = 0;
    cursor = 0;
    spawnAccum = 0;
    plife.fill(0);
    rngState = 0x9e3779b9 ^ (preset.length * 7919);
    const total = stressMode ? (lowMode ? 1000 : 2000) : lowMode ? 70 : 140;
    const color = palette(preset);
    for (let i = 0; i < total; i += 1) {
      const spreadKind = preset;
      if (spreadKind === 'rain' || spreadKind === 'snow') {
        addParticle(
          rnd() * 240,
          -rnd() * 120,
          spreadKind === 'rain' ? 28 + (rnd() - 0.5) * 20 : (rnd() - 0.5) * 18,
          spreadKind === 'rain' ? 180 + rnd() * 90 : 26 + rnd() * 24,
          (1.1 + rnd() * 1.4) * (stressMode ? 4 : 1),
          spreadKind === 'rain' ? 2 : 3,
          color,
        );
      } else if (spreadKind === 'fireflies') {
        addParticle(
          rnd() * 240,
          12 + rnd() * 116,
          (rnd() - 0.5) * 26,
          (rnd() - 0.5) * 18,
          (1 + rnd() * 2) * (stressMode ? 4 : 1),
          2 + rnd() * 2,
          color,
        );
      } else {
        const ang = spreadKind === 'explosion' ? rnd() * Math.PI * 2 : (-Math.PI / 2) + (rnd() - 0.5) * 1.4;
        const speed = (spreadKind === 'dust' ? 24 : 60) * (0.3 + rnd());
        addParticle(
          120 + (rnd() - 0.5) * 8,
          76 + (rnd() - 0.5) * 8,
          Math.cos(ang) * speed,
          Math.sin(ang) * speed,
          (0.5 + rnd() * 0.8) * (stressMode ? 5 : 1),
          spreadKind === 'explosion' ? 3.2 : 2.4,
          color,
        );
      }
    }
    previewCount = alive;
  }

  function drawStep(dt: number): void {
    const el = canvasEl;
    if (!el) return;
    const ctx = el.getContext('2d');
    if (!ctx) return;
    const w = el.width;
    const h = el.height;
    ctx.fillStyle = '#0b1120';
    ctx.fillRect(0, 0, w, h);
    ctx.fillStyle = 'rgba(255,255,255,0.05)';
    for (let gy = 16; gy < h; gy += 16) ctx.fillRect(0, gy, w, 1);
    const target = stress ? (previewLow ? 1000 : 2000) : previewLow ? 70 : 140;
    if (alive < target) {
      spawnAccum += target * dt * (stress ? 2 : 1);
      const add = Math.min(stress ? 200 : 80, Math.floor(spawnAccum));
      if (add > 0) {
        spawnAccum -= add;
        const color = palette(previewPreset);
        for (let i = 0; i < add; i += 1) {
          const ang = previewPreset === 'explosion' ? rnd() * Math.PI * 2 : -Math.PI / 2 + (rnd() - 0.5) * 1.4;
          addParticle(
            120 + (rnd() - 0.5) * 10,
            80 + (rnd() - 0.5) * 10,
            Math.cos(ang) * (40 + rnd() * 60),
            Math.sin(ang) * (40 + rnd() * 60),
            0.6 + rnd() * 0.8,
            2.6,
            color,
          );
        }
      }
    }
    let live = 0;
    for (let i = 0; i < MAX_PREVIEW; i += 1) {
      let life = plife[i] ?? 0;
      if (life <= 0) continue;
      life -= dt;
      plife[i] = life;
      if (life <= 0) continue;
      let x = px[i] ?? 0;
      let y = py[i] ?? 0;
      let vx = pvx[i] ?? 0;
      let vy = pvy[i] ?? 0;
      if (previewPreset === 'explosion' || previewPreset === 'dust') {
        vy += (previewPreset === 'explosion' ? 90 : -10) * dt;
      }
      if (previewPreset === 'rain') vy = Math.abs(vy);
      if (previewPreset === 'snow') vx += Math.sin(life * 6) * 6 * dt;
      vx *= 0.995;
      x += vx * dt;
      y += vy * dt;
      if (x < -10) x += w + 20;
      if (x > w + 10) x -= w + 20;
      if (y < -10) y += h + 20;
      if (y > h + 10) y -= h + 20;
      px[i] = x;
      py[i] = y;
      pvx[i] = vx;
      pvy[i] = vy;
      const maxLife = pmax[i] ?? 1;
      const size = psize[i] ?? 2;
      const fade = Math.max(0, Math.min(1, life / maxLife));
      ctx.globalAlpha = fade;
      ctx.fillStyle = `rgb(${Math.round((pr[i] ?? 1) * 255)},${Math.round((pg[i] ?? 1) * 255)},${Math.round((pb[i] ?? 1) * 255)})`;
      ctx.fillRect(x - size / 2, y - size / 2, size, size);
      live += 1;
    }
    ctx.globalAlpha = 1;
    alive = live;
    previewCount = live;
  }

  function frame(now: number): void {
    const dt = Math.min(0.05, lastTime === 0 ? 0.016 : (now - lastTime) / 1000);
    lastTime = now;
    const workStart = performance.now();
    drawStep(dt);
    workAccum += performance.now() - workStart;
    fpsAccum += dt;
    fpsFrames += 1;
    if (fpsAccum >= 0.4) {
      previewFps = Math.round(fpsFrames / fpsAccum);
      previewWorkMs = workAccum / Math.max(1, fpsFrames);
      fpsAccum = 0;
      fpsFrames = 0;
      workAccum = 0;
    }
    raf = requestAnimationFrame(frame);
  }

  $effect(() => {
    const presetNow = previewPreset;
    const lowNow = previewLow;
    const stressNow = stress;
    seedPreview(presetNow, lowNow, stressNow);
    const reduce =
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduce) {
      for (let i = 0; i < 22; i += 1) drawStep(1 / 60);
      previewFps = 60;
      previewWorkMs = 0;
      return;
    }
    if (canvasEl && raf === 0) {
      lastTime = 0;
      raf = requestAnimationFrame(frame);
    }
  });

  onDestroy(() => {
    if (raf !== 0) cancelAnimationFrame(raf);
    raf = 0;
  });

  function send(commands: CommandDto[], labelFa: string, labelEn: string): void {
    void onApply(commands, labelFa, labelEn).catch(() => undefined);
  }

  function defaultEmitter(): ParticleEmitterDto {
    const color = previewPreset === 'fireflies' ? '#b8ff73' : '#ffd166';
    return {
      type: 'particleEmitter',
      preset: previewPreset,
      rate: 24,
      lifetime: 0.8,
      speed: 120,
      spread: 360,
      size: 5,
      color,
      active: true,
      visualOnly: true,
    };
  }

  function addEmitter(): void {
    if (!selected || emitter) return;
    send(
      [{ type: 'addComponent', entity: selected.id, component: defaultEmitter() as ComponentDto }],
      'افزودن ذره‌ساز',
      'Add particle emitter',
    );
  }

  function updateEmitter(patch: Partial<ParticleEmitterDto>): void {
    if (!selected || !emitter) return;
    send(
      [{ type: 'setParticleEmitter', entity: selected.id, emitter: { ...emitter, ...patch } }],
      'تنظیم ذره‌ساز',
      'Tune particle emitter',
    );
  }

  function num(event: Event): number | null {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) ? value : null;
  }

  function setEmitterNum(
    key: 'rate' | 'lifetime' | 'speed' | 'spread' | 'size',
    event: Event,
    min: number,
    max: number,
  ): void {
    const value = num(event);
    if (value === null) return;
    updateEmitter({ [key]: Math.min(max, Math.max(min, value)) });
  }

  function setWeather(weatherNext: WeatherSettingsDto | null): void {
    if (activeSceneId === null) return;
    send(
      [{ type: 'setSceneWeather', scene: activeSceneId, weather: weatherNext }],
      'تنظیم آب‌وهوای صحنه',
      'Adjust scene weather',
    );
  }

  function setWeatherKind(kind: WeatherKindId): void {
    if (kind === 'none') {
      setWeather(null);
    } else {
      setWeather({ ...weather, kind });
    }
  }

  function setWeatherNum(key: 'intensity' | 'wind', event: Event, min: number, max: number): void {
    const value = num(event);
    if (value === null) return;
    setWeather({ ...weather, [key]: Math.min(max, Math.max(min, value)) });
  }
</script>

<div class="effects-panel" data-testid="effects-panel">
  <section class="card">
    <div class="row-head">
      <h3>{copy.qualityTitle}</h3>
      <span class="badge" data-testid="effects-fps">{copy.fps}: {previewFps}</span>
    </div>
    <div class="seg">
      <button
        type="button"
        class="seg-btn {!previewLow ? 'active' : ''}"
        data-testid="quality-high"
        aria-pressed={!previewLow}
        onclick={() => (previewLow = false)}
      >
        {copy.qualityHigh}
      </button>
      <button
        type="button"
        class="seg-btn {previewLow ? 'active' : ''}"
        data-testid="quality-low"
        aria-pressed={previewLow}
        onclick={() => (previewLow = true)}
      >
        {copy.qualityLow}
      </button>
    </div>
    <p class="hint">{copy.qualityHint}</p>
    <button
      type="button"
      class="mini-btn {stress ? 'primary' : ''}"
      data-testid="stress-toggle"
      aria-pressed={stress}
      onclick={() => (stress = !stress)}
    >
      {copy.stress}
    </button>
    <p class="hint">{copy.stressHint}</p>
  </section>

  <section class="card">
    <h3>{copy.presetsTitle}</h3>
    <p class="hint">{copy.presetsHint}</p>
    <div class="preset-grid" data-testid="effects-presets">
      {#each PRESETS as preset (preset)}
        <button
          type="button"
          class="preset-card {previewPreset === preset ? 'active' : ''}"
          data-testid="effects-preset-{preset}"
          aria-pressed={previewPreset === preset}
          onclick={() => (previewPreset = preset)}
        >
          <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            {#if preset === 'explosion'}
              <path d="M12 3v4M12 17v4M3 12h4M17 12h4M5.6 5.6l2.8 2.8M15.6 15.6l2.8 2.8M18.4 5.6l-2.8 2.8M8.4 15.6l-2.8 2.8" />
              <circle cx="12" cy="12" r="2.2" />
            {:else if preset === 'sparkle'}
              <path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z" />
            {:else if preset === 'dust'}
              <circle cx="7" cy="15" r="2" /><circle cx="13" cy="11" r="2.6" /><circle cx="18" cy="16" r="1.6" />
            {:else if preset === 'rain'}
              <path d="M7 4l-1 5M12 3l-1 6M17 4l-1 5M9 13l-1 6M15 12l-1 7" />
            {:else if preset === 'snow'}
              <path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9" />
            {:else}
              <circle cx="8" cy="9" r="1.6" /><circle cx="16" cy="14" r="1.4" /><path d="M10 16c2-1 3-1 4 0" />
            {/if}
          </svg>
          <span>{copy.presets[preset]}</span>
        </button>
      {/each}
    </div>
    <div class="preview-box">
      <div class="row-head">
        <span class="field-label">{copy.previewTitle}</span>
        <span class="badge" data-testid="effects-particle-count" data-count={previewCount}>
          {copy.particleCount}: {previewCount}
        </span>
      </div>
      <canvas
        bind:this={canvasEl}
        class="preview-canvas"
        width="240"
        height="140"
        data-testid="effects-preview-canvas"
        data-preset={previewPreset}
        data-low={previewLow ? 'true' : 'false'}
        data-stress={stress ? 'true' : 'false'}
        data-fps={previewFps}
        data-work-ms={previewWorkMs.toFixed(3)}
        aria-label={copy.previewTitle}
      ></canvas>
      <p class="hint">{copy.previewHint}</p>
    </div>
  </section>

  <section class="card">
    <h3>{copy.emitterTitle}</h3>
    <p class="hint">{copy.emitterHint}</p>
    {#if selected}
      {#if !emitter}
        <button type="button" class="mini-btn primary" data-testid="add-particle-emitter" onclick={addEmitter}>
          + {copy.addEmitter}
        </button>
      {:else}
        <label class="field">
          <span>{copy.emitterPreset}</span>
          <select
            value={emitter.preset}
            data-testid="emitter-preset"
            onchange={(event) =>
              updateEmitter({ preset: (event.currentTarget as HTMLSelectElement).value as ParticlePresetId })}
          >
            {#each PRESETS as preset (preset)}
              <option value={preset}>{copy.presets[preset]}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span>{copy.rate} <b>{Math.round(emitter.rate)}</b></span>
          <input
            type="range"
            min="0"
            max="200"
            step="2"
            value={emitter.rate}
            data-testid="emitter-rate"
            onchange={(event) => setEmitterNum('rate', event, 0, 500)}
          />
        </label>
        <label class="field">
          <span>{copy.lifetime} <b>{emitter.lifetime.toFixed(2)}</b></span>
          <input
            type="range"
            min="0.1"
            max="3"
            step="0.05"
            value={emitter.lifetime}
            data-testid="emitter-lifetime"
            onchange={(event) => setEmitterNum('lifetime', event, 0.05, 10)}
          />
        </label>
        <div class="two-col">
          <label class="field">
            <span>{copy.speed}</span>
            <input
              type="number"
              min="0"
              max="2000"
              value={emitter.speed}
              data-testid="emitter-speed"
              onchange={(event) => setEmitterNum('speed', event, 0, 2000)}
            />
          </label>
          <label class="field">
            <span>{copy.spread}</span>
            <input
              type="number"
              min="0"
              max="360"
              value={emitter.spread}
              data-testid="emitter-spread"
              onchange={(event) => setEmitterNum('spread', event, 0, 360)}
            />
          </label>
        </div>
        <div class="two-col">
          <label class="field">
            <span>{copy.size}</span>
            <input
              type="number"
              min="0.5"
              max="64"
              step="0.5"
              value={emitter.size}
              data-testid="emitter-size"
              onchange={(event) => setEmitterNum('size', event, 0.5, 64)}
            />
          </label>
          <label class="field">
            <span>{copy.color}</span>
            <input
              type="text"
              value={emitter.color}
              data-testid="emitter-color"
              onchange={(event) => {
                const value = (event.currentTarget as HTMLInputElement).value.trim();
                if (/^#[0-9a-fA-F]{6}$/.test(value)) updateEmitter({ color: value });
              }}
            />
          </label>
        </div>
        <label class="check-row">
          <input
            type="checkbox"
            checked={emitter.active}
            data-testid="emitter-active"
            onchange={(event) => updateEmitter({ active: (event.currentTarget as HTMLInputElement).checked })}
          />
          <span>{copy.active}</span>
        </label>
        <label class="check-row">
          <input
            type="checkbox"
            checked={emitter.visualOnly}
            data-testid="emitter-visual-only"
            onchange={(event) =>
              updateEmitter({ visualOnly: (event.currentTarget as HTMLInputElement).checked })}
          />
          <span>{copy.visualOnly}</span>
        </label>
      {/if}
    {:else}
      <p class="hint">{lang === 'fa' ? 'اول یک موجودیت روی صحنه انتخاب کن.' : 'Select an entity on the canvas first.'}</p>
    {/if}
  </section>

  <section class="card">
    <h3>{copy.weatherTitle}</h3>
    <p class="hint">{copy.weatherHint}</p>
    <div class="weather-grid" data-testid="weather-kinds">
      {#each WEATHER as kind (kind)}
        <button
          type="button"
          class="seg-btn {weather.kind === kind ? 'active' : ''}"
          data-testid="weather-kind-{kind}"
          aria-pressed={weather.kind === kind}
          onclick={() => setWeatherKind(kind)}
        >
          {copy.weatherKinds[kind]}
        </button>
      {/each}
    </div>
    <label class="field">
      <span>{copy.weatherIntensity} <b>{weather.intensity.toFixed(2)}</b></span>
      <input
        type="range"
        min="0"
        max="1"
        step="0.05"
        value={weather.intensity}
        data-testid="weather-intensity"
        disabled={weather.kind === 'none'}
        onchange={(event) => setWeatherNum('intensity', event, 0, 1)}
      />
    </label>
    <label class="field">
      <span>{copy.weatherWind} <b>{Math.round(weather.wind)}</b></span>
      <input
        type="range"
        min="-300"
        max="300"
        step="10"
        value={weather.wind}
        data-testid="weather-wind"
        disabled={weather.kind === 'none'}
        onchange={(event) => setWeatherNum('wind', event, -500, 500)}
      />
    </label>
  </section>
</div>

<style>
  .effects-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    font-size: 12px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.025);
  }
  h3 {
    margin: 0;
    font-size: 12.5px;
    font-weight: 700;
  }
  .row-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 8px;
  }
  .field-label {
    color: var(--muted, #9aa9c4);
    font-size: 11px;
  }
  .badge {
    padding: 2px 7px;
    border-radius: 999px;
    background: rgb(95 208 255 / 0.14);
    color: #c9f1ff;
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .hint {
    margin: 0;
    color: var(--muted, #9aa9c4);
    font-size: 10.5px;
    line-height: 1.55;
  }
  .seg {
    display: flex;
    gap: 5px;
  }
  .seg-btn {
    flex: 1;
    padding: 6px 5px;
    border-radius: 8px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.03);
    color: var(--muted, #9aa9c4);
    font: inherit;
    font-size: 10px;
    cursor: pointer;
  }
  .seg-btn.active {
    border-color: #5fd0ff;
    background: rgb(95 208 255 / 0.16);
    color: #dcf6ff;
    font-weight: 600;
  }
  .mini-btn {
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.04);
    color: var(--text, #e8eefc);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
  }
  .mini-btn.primary {
    background: rgb(95 208 255 / 0.16);
    border-color: rgb(95 208 255 / 0.55);
    color: #d9f4ff;
    font-weight: 600;
  }
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
  }
  .preset-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 7px 4px;
    border-radius: 10px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.03);
    color: var(--muted, #9aa9c4);
    font: inherit;
    font-size: 10px;
    cursor: pointer;
  }
  .preset-card.active {
    border-color: #ffd166;
    background: rgb(255 209 102 / 0.14);
    color: #ffe3a3;
  }
  .preview-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .preview-canvas {
    width: 100%;
    height: 140px;
    display: block;
    border-radius: 10px;
    border: 1px solid rgb(95 208 255 / 0.2);
    background: #0b1120;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 10.5px;
    color: var(--muted, #9aa9c4);
    flex: 1;
    min-width: 0;
  }
  .field span {
    display: flex;
    justify-content: space-between;
    gap: 4px;
  }
  .field b {
    color: var(--text, #e8eefc);
    font-variant-numeric: tabular-nums;
  }
  .field input[type='number'],
  .field input[type='text'],
  .field select {
    width: 100%;
    box-sizing: border-box;
    padding: 5px 6px;
    border-radius: 8px;
    border: 1px solid var(--border, #2a3348);
    background: #0d1220;
    color: var(--text, #e8eefc);
    font: inherit;
    font-size: 10.5px;
  }
  .field input[type='range'] {
    width: 100%;
    accent-color: #5fd0ff;
  }
  .two-col {
    display: flex;
    gap: 6px;
  }
  .check-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10.5px;
    color: var(--text, #e8eefc);
  }
  .check-row input {
    accent-color: #5fd0ff;
  }
  .weather-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 5px;
  }
</style>
