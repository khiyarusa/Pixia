<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang, type SynthPresetId } from './i18n';
  import type { AudioSettingsDto, CommandDto, ProjectDto } from './bridge';
  import { soundUrl, registerAudioAsset } from './audio';
  import { saveImportedAsset } from './storage';
  import { drawWaveform, wavPeaks } from './waveform';
  import { bytesToBase64, SYNTH_PRESETS, synthPresetWav } from './audioSynth';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    activeSceneId: number | null;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, activeSceneId, onApply }: Props = $props();
  const t = $derived(COPY[lang].editor);
  const s = $derived(t.soundUi);

  const DEFAULT_AUDIO: AudioSettingsDto = {
    masterVolume: 1,
    musicVolume: 0.8,
    sfxVolume: 0.9,
    uiVolume: 0.8,
    mutedOnBlur: true,
    crossfade: 0.6,
    loopStart: 0,
    loopEnd: 0,
  };

  const audio = $derived<AudioSettingsDto>({ ...DEFAULT_AUDIO, ...(project.audio ?? {}) });
  const activeScene = $derived(project.scenes.find((scene) => scene.id === activeSceneId) ?? null);
  const musicAssets = $derived(project.assets.filter((asset) => asset.kind === 'music'));
  const libraryClips = $derived([
    { clip: 'jump', label: s.presets.jump, kind: 'sfx' },
    { clip: 'coin', label: s.presets.coin, kind: 'sfx' },
    { clip: 'hurt', label: lang === 'fa' ? 'آسیب' : 'Hurt', kind: 'sfx' },
    { clip: 'checkpoint', label: s.presets.checkpoint, kind: 'sfx' },
    { clip: 'win', label: lang === 'fa' ? 'برد' : 'Win', kind: 'sfx' },
    { clip: 'music', label: lang === 'fa' ? 'موسیقی مرحله' : 'Level music', kind: 'music' },
  ]);

  let synthPreset = $state<SynthPresetId>('coin');
  let synthPitch = $state(1);
  let synthLength = $state(0.25);
  let adding = $state(false);
  let savedNotice = $state(false);
  let previewName = $state('');
  let previewIsSynth = $state(false);
  let peaks = $state<number[]>([]);
  let waveLabel = $state('');
  let waveCanvas = $state<HTMLCanvasElement | null>(null);
  let synthCanvas = $state<HTMLCanvasElement | null>(null);
  let synthPeaks = $state<number[]>([]);
  let synthWaveKey = $state(0);
  let previewAudio: HTMLAudioElement | null = null;
  let previewUrl: string | null = null;

  $effect(() => {
    if (waveCanvas) drawWaveform(waveCanvas, peaks);
  });
  $effect(() => {
    if (synthCanvas) {
      void synthWaveKey;
      drawWaveform(synthCanvas, synthPeaks);
    }
  });

  function stopPreview(): void {
    if (previewAudio) {
      previewAudio.pause();
      previewAudio = null;
    }
    if (previewUrl) {
      URL.revokeObjectURL(previewUrl);
      previewUrl = null;
    }
    previewName = '';
  }

  onMount(() => {
    void refreshSynthPreview();
    return () => stopPreview();
  });

  async function applyAudio(patch: Partial<AudioSettingsDto>, label?: string): Promise<void> {
    const next: AudioSettingsDto = { ...audio, ...patch };
    await onApply(
      [{ type: 'setAudioSettings', settings: next }],
      label ? `تغییر ${label}` : 'تنظیم صدای بازی',
      label ? `Edit ${label}` : 'Adjust game audio',
    );
  }

  const FIELD_LABELS = $derived<Record<keyof AudioSettingsDto, string>>({
    masterVolume: s.master,
    musicVolume: s.music,
    sfxVolume: s.sfx,
    uiVolume: s.ui,
    mutedOnBlur: s.mutedOnBlur,
    crossfade: s.crossfade,
    loopStart: s.loopStart,
    loopEnd: s.loopEnd,
  });

  function onRange(
    event: Event,
    field: keyof AudioSettingsDto,
    _fallback: number,
    min: number,
    max: number,
  ): void {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    if (!Number.isFinite(value)) return;
    const clamped = Math.max(min, Math.min(max, value));
    if (Math.abs(Number(audio[field]) - clamped) < 1e-6) return;
    void applyAudio(
      { [field]: clamped } as Partial<AudioSettingsDto>,
      FIELD_LABELS[field],
    );
  }

  async function playLibraryClip(clip: string, label: string): Promise<void> {
    if (previewName === clip) {
      stopPreview();
      return;
    }
    stopPreview();
    const url = soundUrl(clip);
    if (!url) return;
    previewIsSynth = false;
    try {
      const response = await fetch(url);
      const bytes = new Uint8Array(await response.arrayBuffer());
      peaks = wavPeaks(bytes, 72).peaks;
      waveLabel = label;
    } catch {
      peaks = [];
      waveLabel = label;
    }
    const element = new Audio(url);
    element.volume = 0.7;
    previewAudio = element;
    previewName = clip;
    element.onended = () => {
      if (previewName === clip) previewName = '';
    };
    void element.play().catch(() => undefined);
  }

  async function renderSynth(): Promise<{ bytes: Uint8Array; url: string } | null> {
    try {
      const bytes = await synthPresetWav(synthPreset, synthPitch, synthLength, 44_100);
      synthPeaks = wavPeaks(bytes, 72).peaks;
      synthWaveKey += 1;
      const blob = new Blob([bytes.slice().buffer], { type: 'audio/wav' });
      const url = URL.createObjectURL(blob);
      return { bytes, url };
    } catch {
      return null;
    }
  }

  async function refreshSynthPreview(): Promise<void> {
    const rendered = await renderSynth();
    if (!rendered) return;
    URL.revokeObjectURL(rendered.url);
  }

  async function playSynth(): Promise<void> {
    stopPreview();
    previewIsSynth = true;
    const rendered = await renderSynth();
    if (!rendered) return;
    previewUrl = rendered.url;
    const element = new Audio(rendered.url);
    element.volume = 0.75;
    previewAudio = element;
    previewName = 'synth';
    element.onended = () => {
      if (previewName === 'synth') previewName = '';
    };
    void element.play().catch(() => undefined);
  }

  async function addSynthToProject(): Promise<void> {
    if (adding) return;
    adding = true;
    savedNotice = false;
    try {
      const rendered = await renderSynth();
      if (!rendered) return;
      const base64 = bytesToBase64(rendered.bytes);
      const id = project.nextId;
      const path = `assets/pixia/synth-${synthPreset}-${id}.wav`;
      registerAudioAsset(path, base64);
      saveImportedAsset(path, base64);
      const label = s.presets[synthPreset];
      await onApply(
        [
          {
            type: 'addAsset',
            asset: {
              id,
              name: `${label} ${lang === 'fa' ? 'ساز' : 'synth'}`,
              kind: 'sound',
              path,
              source: 'Pixia built-in SFX synth (Rust pixia-audio)',
              licence: 'CC0-1.0',
              frames: 1,
            },
          },
        ],
        `ساختن افکت صوتی «${label}»`,
        `Create SFX "${label}"`,
      );
      savedNotice = true;
      if (rendered.url && previewIsSynth) URL.revokeObjectURL(rendered.url);
    } catch {
      savedNotice = false;
    } finally {
      adding = false;
    }
  }

  function setSceneMusic(value: string): void {
    if (!activeSceneId) return;
    const music = value === '' ? null : Number(value);
    if ((activeScene?.music ?? null) === (music ?? null)) return;
    void onApply(
      [{ type: 'setSceneMusic', scene: activeSceneId, music }],
      'انتخاب موسیقی صحنه',
      'Choose scene music',
    );
  }

  async function choosePreset(preset: SynthPresetId): Promise<void> {
    synthPreset = preset;
    previewIsSynth = true;
    await refreshSynthPreview();
  }

  function onSynthSlider(field: 'pitch' | 'length', event: Event): void {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    if (!Number.isFinite(value)) return;
    if (field === 'pitch') synthPitch = Math.max(0.5, Math.min(2, value));
    else synthLength = Math.max(0.05, Math.min(1, value));
    if (field === 'pitch') previewIsSynth = true;
    void refreshSynthPreview();
  }
</script>

<div class="sound-panel" data-testid="sound-panel">
  <div class="section-head">
    <h3>{s.title}</h3>
    <p>{s.subtitle}</p>
  </div>

  <section class="sound-card" data-testid="audio-buses">
    <h4>{s.busesTitle}</h4>
    {#each [
      { field: 'masterVolume' as const, label: s.master },
      { field: 'musicVolume' as const, label: s.music },
      { field: 'sfxVolume' as const, label: s.sfx },
      { field: 'uiVolume' as const, label: s.ui },
    ] as row (row.field)}
      <label class="slider-field">
        <span class="slider-head">
          <span>{row.label}</span>
          <em dir="ltr">{Math.round(audio[row.field] * 100)}%</em>
        </span>
        <input
          type="range"
          min="0"
          max="1"
          step="0.05"
          value={audio[row.field]}
          data-testid="audio-{row.field}"
          aria-label={row.label}
          onchange={(event) => onRange(event, row.field, 0.8, 0, 1)}
        />
      </label>
    {/each}
    <label class="slider-field">
      <span class="slider-head">
        <span>{s.crossfade}</span>
        <em dir="ltr">{audio.crossfade.toFixed(1)} s</em>
      </span>
      <input
        type="range"
        min="0"
        max="3"
        step="0.1"
        value={audio.crossfade}
        data-testid="audio-crossfade"
        aria-label={s.crossfade}
        onchange={(event) => onRange(event, 'crossfade', 0.6, 0, 5)}
      />
    </label>
    <div class="field-grid">
      <label class="field">
        <span>{s.loopStart}</span>
        <input
          type="number"
          min="0"
          max="60"
          step="0.1"
          value={audio.loopStart}
          data-testid="audio-loop-start"
          onchange={(event) => onRange(event, 'loopStart', 0, 0, 600)}
        />
      </label>
      <label class="field">
        <span>{s.loopEnd}</span>
        <input
          type="number"
          min="0"
          max="60"
          step="0.1"
          value={audio.loopEnd}
          data-testid="audio-loop-end"
          onchange={(event) => onRange(event, 'loopEnd', 0, 0, 600)}
        />
      </label>
    </div>
    <label class="check-field">
      <input
        type="checkbox"
        checked={audio.mutedOnBlur}
        data-testid="audio-muted-on-blur"
        onchange={(event) =>
          void applyAudio({ mutedOnBlur: event.currentTarget.checked }, s.mutedOnBlur)}
      />
      <span>{s.mutedOnBlur}</span>
    </label>
  </section>

  <section class="sound-card" data-testid="scene-music-card">
    <label class="field">
      <span>{s.sceneMusic}</span>
      <select
        value={activeScene?.music ?? ''}
        data-testid="scene-music-select"
        onchange={(event) => setSceneMusic(event.currentTarget.value)}
      >
        <option value="">{s.sceneMusicNone}</option>
        {#each musicAssets as asset (asset.id)}
          <option value={asset.id}>{asset.name}</option>
        {/each}
      </select>
    </label>
  </section>

  <section class="sound-card" data-testid="sound-library">
    <h4>{s.libraryTitle}</h4>
    <p class="card-note">{s.libraryNote}</p>
    <div class="library-list">
      {#each libraryClips as item (item.clip)}
        <div class="library-row" data-testid="library-{item.clip}">
          <div class="library-meta">
            <strong>{item.label}</strong>
            <span class="library-tag">CC0 · {item.kind === 'music' ? 'music' : 'SFX'}</span>
          </div>
          <button
            type="button"
            class="mini-btn"
            data-testid="library-play-{item.clip}"
            onclick={() => void playLibraryClip(item.clip, item.label)}
          >
            {previewName === item.clip ? s.stop : s.play}
          </button>
        </div>
      {/each}
    </div>
    <div class="wave-box">
      <span class="wave-label">{s.waveform}{waveLabel ? ` · ${waveLabel}` : ''}</span>
      <canvas class="wave-canvas" bind:this={waveCanvas} data-testid="library-waveform"></canvas>
    </div>
  </section>

  <section class="sound-card" data-testid="synth-card">
    <h4>{s.synthTitle}</h4>
    <p class="card-note">{s.synthNote}</p>
    <div class="preset-grid">
      {#each SYNTH_PRESETS as preset (preset)}
        <button
          type="button"
          class="preset-chip {synthPreset === preset ? 'active' : ''}"
          data-testid="synth-preset-{preset}"
          onclick={() => void choosePreset(preset)}
        >
          {s.presets[preset]}
        </button>
      {/each}
    </div>
    <label class="slider-field">
      <span class="slider-head">
        <span>{s.pitch}</span>
        <em dir="ltr">{synthPitch.toFixed(2)}×</em>
      </span>
      <input
        type="range"
        min="0.5"
        max="2"
        step="0.05"
        value={synthPitch}
        data-testid="synth-pitch"
        aria-label={s.pitch}
        onchange={(event) => onSynthSlider('pitch', event)}
      />
    </label>
    <label class="slider-field">
      <span class="slider-head">
        <span>{s.length}</span>
        <em dir="ltr">{synthLength.toFixed(2)} s</em>
      </span>
      <input
        type="range"
        min="0.05"
        max="1"
        step="0.01"
        value={synthLength}
        data-testid="synth-length"
        aria-label={s.length}
        onchange={(event) => onSynthSlider('length', event)}
      />
    </label>
    <div class="wave-box">
      <span class="wave-label">{s.waveform}</span>
      <canvas class="wave-canvas" bind:this={synthCanvas} data-testid="synth-waveform"></canvas>
    </div>
    <div class="synth-actions">
      <button
        type="button"
        class="mini-btn"
        data-testid="synth-preview"
        onclick={() => void playSynth()}
      >
        {previewIsSynth && previewName === 'synth' ? s.stop : s.play}
      </button>
      <button
        type="button"
        class="mini-btn primary"
        data-testid="synth-add"
        disabled={adding}
        onclick={() => void addSynthToProject()}
      >
        {adding ? s.adding : s.addToProject}
      </button>
    </div>
    {#if savedNotice}
      <p class="saved-note" role="status" data-testid="synth-saved">{s.savedToast}</p>
    {/if}
  </section>
</div>

<style>
  .sound-panel {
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
  .card-note {
    margin: 0 0 8px;
    font-size: 12px;
    line-height: 1.65;
    color: var(--muted, #9aa9c4);
  }
  .sound-card {
    padding: 12px;
    border: 1px solid var(--line, #27344d);
    border-radius: 12px;
    background: color-mix(in srgb, var(--panel, #111827) 86%, transparent);
  }
  .sound-card h4 {
    margin: 0 0 8px;
    font-size: 13px;
  }
  .slider-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-bottom: 8px;
    font-size: 12px;
  }
  .slider-head {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .slider-head em {
    font-style: normal;
    color: var(--accent, #5fd0ff);
    font-variant-numeric: tabular-nums;
  }
  .slider-field input[type='range'],
  .sound-panel input[type='range'] {
    width: 100%;
    accent-color: var(--accent, #5fd0ff);
  }
  .field-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 8px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
  }
  .field input,
  .field select {
    width: 100%;
    border-radius: 8px;
    border: 1px solid var(--line, #27344d);
    background: #0b1220;
    color: inherit;
    padding: 6px 8px;
    font: inherit;
  }
  .check-field {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
  }
  .library-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 8px;
  }
  .library-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 8px;
    border-radius: 9px;
    background: #0b1220;
    border: 1px solid rgb(95 208 255 / 0.14);
  }
  .library-meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
  }
  .library-tag {
    font-size: 10px;
    color: var(--muted, #9aa9c4);
  }
  .mini-btn {
    border-radius: 8px;
    border: 1px solid var(--line, #27344d);
    background: #16233a;
    color: inherit;
    font: inherit;
    font-size: 11px;
    padding: 5px 10px;
    cursor: pointer;
  }
  .mini-btn.primary {
    background: var(--accent, #5fd0ff);
    color: #06121f;
    font-weight: 700;
    border-color: transparent;
  }
  .mini-btn:disabled {
    opacity: 0.6;
    cursor: progress;
  }
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
    margin-bottom: 10px;
  }
  .preset-chip {
    border-radius: 9px;
    border: 1px solid var(--line, #27344d);
    background: #0b1220;
    color: inherit;
    font: inherit;
    font-size: 11px;
    padding: 6px 4px;
    cursor: pointer;
  }
  .preset-chip.active {
    border-color: var(--accent, #5fd0ff);
    background: rgb(95 208 255 / 0.16);
    color: #d9f4ff;
  }
  .wave-box {
    margin: 8px 0;
  }
  .wave-label {
    display: block;
    font-size: 10px;
    color: var(--muted, #9aa9c4);
    margin-bottom: 4px;
  }
  .wave-canvas {
    width: 100%;
    height: 54px;
    display: block;
    border-radius: 8px;
    border: 1px solid rgb(95 208 255 / 0.16);
  }
  .synth-actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
  }
  .saved-note {
    margin: 8px 0 0;
    font-size: 11px;
    color: #86efac;
  }
</style>
