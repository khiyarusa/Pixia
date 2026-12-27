// WebAudio game audio engine (stage 16): music/SFX/UI buses, pooled SFX voices
// (cap 32), music crossfade + loop points, spatial emitters, mute on blur.
// UI glue only — all simulation events/pan/volume come from the Rust core.

export const MAX_SFX_VOICES = 32;

export interface AudioBusSettings {
  masterVolume: number;
  musicVolume: number;
  sfxVolume: number;
  uiVolume: number;
  mutedOnBlur: boolean;
  crossfade: number;
  loopStart: number;
  loopEnd: number;
}

export interface EmitterSoundState {
  id: number;
  clip: string;
  volume: number;
  pan: number;
  loop: boolean;
}

export interface AudioDebugState {
  context: 'unavailable' | 'suspended' | 'running' | 'closed';
  unlocked: boolean;
  blurred: boolean;
  music: string;
  voices: number;
  emitters: number;
  buses: { master: number; music: number; sfx: number; ui: number };
}

export function defaultAudioBusSettings(): AudioBusSettings {
  return {
    masterVolume: 1,
    musicVolume: 0.8,
    sfxVolume: 0.9,
    uiVolume: 0.8,
    mutedOnBlur: true,
    crossfade: 0.6,
    loopStart: 0,
    loopEnd: 0,
  };
}

export function clampUnit(value: number, fallback = 0): number {
  if (!Number.isFinite(value)) return fallback;
  return Math.max(0, Math.min(1, value));
}

/** Pure gain calculation for one bus, kept testable without WebAudio. */
export function busGain(volume: number, master: number, muted: boolean): number {
  if (muted) return 0;
  return clampUnit(volume) * clampUnit(master, 1);
}

/** Chooses which pooled voice to evict when the 32-voice cap is exceeded. */
export function nextVoiceToEvict(count: number, cap = MAX_SFX_VOICES): number {
  if (count < cap) return -1;
  return 0;
}

type AudioContextCtor = new () => AudioContext;

function audioContextCtor(): AudioContextCtor | null {
  if (typeof window === 'undefined') return null;
  const candidate =
    (window as unknown as { AudioContext?: AudioContextCtor; webkitAudioContext?: AudioContextCtor })
      .AudioContext ??
    (window as unknown as { webkitAudioContext?: AudioContextCtor }).webkitAudioContext ??
    null;
  return candidate;
}

interface MusicChannel {
  name: string;
  source: AudioBufferSourceNode;
  gain: GainNode;
}

interface VoiceChannel {
  clip: string;
  source: AudioBufferSourceNode;
  gain: GainNode;
  panner: StereoPannerNode | null;
  ended: boolean;
}

interface EmitterChannel {
  clip: string;
  source: AudioBufferSourceNode | null;
  gain: GainNode;
  panner: StereoPannerNode;
  loop: boolean;
  started: boolean;
}

export class GameAudio {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  private musicBus: GainNode | null = null;
  private sfxBus: GainNode | null = null;
  private uiBus: GainNode | null = null;
  private compressor: DynamicsCompressorNode | null = null;
  private settings: AudioBusSettings;
  private readonly resolveUrl: (clip: string) => string | undefined;
  private readonly onState?: () => void;
  private readonly buffers = new Map<string, AudioBuffer>();
  private readonly loading = new Map<string, Promise<AudioBuffer | null>>();
  private music: MusicChannel | null = null;
  private outgoing: MusicChannel[] = [];
  private musicRequest = 0;
  private voices: VoiceChannel[] = [];
  private emitters = new Map<number, EmitterChannel>();
  private blurred = false;
  private unlocked = false;
  private disposed = false;
  private onBlurListener: (() => void) | null = null;
  private onFocusListener: (() => void) | null = null;

  constructor(
    settings: AudioBusSettings,
    resolveUrl: (clip: string) => string | undefined,
    onState?: () => void,
  ) {
    this.settings = { ...defaultAudioBusSettings(), ...settings };
    this.resolveUrl = resolveUrl;
    this.onState = onState;
  }

  /** Called from a real user gesture (start button / first pointer). */
  unlock(): void {
    if (this.disposed) return;
    if (!this.ctx) {
      const Ctor = audioContextCtor();
      if (!Ctor) {
        this.emitState();
        return;
      }
      try {
        this.ctx = new Ctor();
        const ctx = this.ctx;
        this.compressor = ctx.createDynamicsCompressor();
        this.compressor.threshold.value = -6;
        this.compressor.knee.value = 6;
        this.compressor.ratio.value = 12;
        this.compressor.attack.value = 0.003;
        this.compressor.release.value = 0.12;
        this.master = ctx.createGain();
        this.musicBus = ctx.createGain();
        this.sfxBus = ctx.createGain();
        this.uiBus = ctx.createGain();
        this.musicBus.connect(this.master);
        this.sfxBus.connect(this.master);
        this.uiBus.connect(this.master);
        this.master.connect(this.compressor);
        this.compressor.connect(ctx.destination);
        this.applyGains();
        this.attachLifecycle();
      } catch {
        this.ctx = null;
      }
    }
    this.unlocked = true;
    if (this.ctx && this.ctx.state === 'suspended') {
      void this.ctx.resume().catch(() => undefined);
    }
    this.emitState();
  }

  updateSettings(settings: AudioBusSettings): void {
    this.settings = { ...defaultAudioBusSettings(), ...settings };
    this.applyGains();
    if (this.music && this.ctx) {
      this.music.source.loopStart = this.loopStartFor(this.music.source.buffer);
      this.music.source.loopEnd = this.loopEndFor(this.music.source.buffer);
    }
    this.emitState();
  }

  private applyGains(): void {
    if (!this.ctx || !this.master || !this.musicBus || !this.sfxBus || !this.uiBus) return;
    const muted = this.blurred && this.settings.mutedOnBlur;
    this.master.gain.value = busGain(this.settings.masterVolume, 1, muted);
    this.musicBus.gain.value = clampUnit(this.settings.musicVolume, 0.8);
    this.sfxBus.gain.value = clampUnit(this.settings.sfxVolume, 0.9);
    this.uiBus.gain.value = clampUnit(this.settings.uiVolume, 0.8);
  }

  private attachLifecycle(): void {
    if (typeof window === 'undefined' || this.onBlurListener) return;
    this.onBlurListener = () => {
      if (!this.settings.mutedOnBlur) return;
      this.blurred = true;
      this.applyGains();
      this.emitState();
    };
    this.onFocusListener = () => {
      this.blurred = false;
      this.applyGains();
      if (this.ctx && this.ctx.state === 'suspended' && this.unlocked) {
        void this.ctx.resume().catch(() => undefined);
      }
      this.emitState();
    };
    window.addEventListener('blur', this.onBlurListener);
    window.addEventListener('focus', this.onFocusListener);
  }

  private loopStartFor(buffer: AudioBuffer | null): number {
    const start = Number.isFinite(this.settings.loopStart) ? this.settings.loopStart : 0;
    if (!buffer) return Math.max(0, start);
    return Math.max(0, Math.min(start, buffer.duration));
  }

  private loopEndFor(buffer: AudioBuffer | null): number {
    const end = Number.isFinite(this.settings.loopEnd) ? this.settings.loopEnd : 0;
    if (!buffer) return 0;
    if (end > this.loopStartFor(buffer)) return Math.min(end, buffer.duration);
    return buffer.duration;
  }

  private emitState(): void {
    this.onState?.();
  }

  isUnlocked(): boolean {
    return this.unlocked && !this.disposed;
  }

  /** Test seam: registers an already decoded buffer under a clip name. */
  registerBuffer(clip: string, buffer: AudioBuffer): void {
    this.buffers.set(clip.toLowerCase(), buffer);
  }

  private async bufferFor(clip: string): Promise<AudioBuffer | null> {
    const key = clip.toLowerCase();
    const cached = this.buffers.get(key);
    if (cached) return cached;
    if (!this.ctx) return null;
    const existing = this.loading.get(key);
    if (existing) return existing;
    const url = this.resolveUrl(clip);
    if (!url) return null;
    const promise = (async () => {
      try {
        const response = await fetch(url);
        const bytes = await response.arrayBuffer();
        const buffer = await this.ctx!.decodeAudioData(bytes);
        this.buffers.set(key, buffer);
        return buffer;
      } catch {
        return null;
      } finally {
        this.loading.delete(key);
      }
    })();
    this.loading.set(key, promise);
    return promise;
  }

  /** Plays a pooled one-shot SFX; bails out if audio is not unlocked yet. */
  playSfx(clip: string, volume = 1, pan = 0, bus: 'sfx' | 'ui' = 'sfx'): void {
    if (!this.ctx || !this.unlocked || this.disposed) return;
    const key = clip.toLowerCase();
    const existing = this.buffers.get(key);
    if (existing) {
      this.startVoice(clip, existing, volume, pan, bus);
    } else {
      void this.bufferFor(clip).then((buffer) => {
        if (buffer) this.startVoice(clip, buffer, volume, pan, bus);
      });
    }
  }

  private startVoice(
    clip: string,
    buffer: AudioBuffer,
    volume: number,
    pan: number,
    bus: 'sfx' | 'ui',
  ): void {
    if (!this.ctx || !this.sfxBus || !this.uiBus || !this.unlocked || this.disposed) return;
    if (this.blurred && this.settings.mutedOnBlur) return;
    this.pruneVoices();
    if (this.voices.length >= MAX_SFX_VOICES) {
      const index = nextVoiceToEvict(this.voices.length);
      if (index >= 0) this.stopVoice(index);
    }
    try {
      const source = this.ctx.createBufferSource();
      source.buffer = buffer;
      const gain = this.ctx.createGain();
      gain.gain.value = clampUnit(volume, 1);
      let panner: StereoPannerNode | null = null;
      const clampedPan = Number.isFinite(pan) ? Math.max(-1, Math.min(1, pan)) : 0;
      if (clampedPan !== 0 && typeof this.ctx.createStereoPanner === 'function') {
        panner = this.ctx.createStereoPanner();
        panner.pan.value = clampedPan;
      }
      if (panner) {
        gain.connect(panner);
        panner.connect(bus === 'ui' ? this.uiBus : this.sfxBus);
      } else {
        gain.connect(bus === 'ui' ? this.uiBus : this.sfxBus);
      }
      const voice: VoiceChannel = { clip, source, gain, panner, ended: false };
      source.onended = () => {
        voice.ended = true;
        const index = this.voices.indexOf(voice);
        if (index >= 0) this.voices.splice(index, 1);
        this.emitState();
      };
      source.connect(gain);
      source.start();
      this.voices.push(voice);
      this.emitState();
    } catch {
      // Voice creation is best-effort; gameplay never blocks on audio.
    }
  }

  private pruneVoices(): void {
    this.voices = this.voices.filter((voice) => {
      if (voice.ended) return false;
      const duration = voice.source.buffer?.duration ?? 0;
      if (duration > 0 && typeof this.ctx !== 'undefined') {
        // Ended callbacks prune normally; this is a safety valve for mocks.
      }
      return true;
    });
  }

  private stopVoice(index: number): void {
    const voice = this.voices[index];
    if (!voice) return;
    this.voices.splice(index, 1);
    try {
      voice.source.stop();
    } catch {
      // already stopped
    }
  }

  /** Switches music with crossfade; the same clip is never restarted. */
  playMusic(clip: string, crossfade = this.settings.crossfade): void {
    if (!this.ctx || !this.unlocked || this.disposed || !this.musicBus) return;
    const key = clip.toLowerCase();
    if (this.music && this.music.name.toLowerCase() === key) return;
    const request = ++this.musicRequest;
    void this.bufferFor(clip).then((buffer) => {
      if (!buffer || request !== this.musicRequest || !this.ctx || !this.musicBus) return;
      if (this.music && this.music.name.toLowerCase() === key) return;
      const ctx = this.ctx;
      const fade = Number.isFinite(crossfade)
        ? Math.max(0, Math.min(5, crossfade))
        : this.settings.crossfade;
      const channel = this.startMusicChannel(key, buffer, fade);
      if (this.music) {
        this.fadeOutMusic(this.music, fade);
      }
      this.music = channel;
      this.emitState();
    });
  }

  private startMusicChannel(name: string, buffer: AudioBuffer, fade: number): MusicChannel {
    const ctx = this.ctx!;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    source.loopStart = this.loopStartFor(buffer);
    source.loopEnd = this.loopEndFor(buffer);
    const gain = ctx.createGain();
    const target = 1;
    const now = ctx.currentTime;
    if (fade > 0.001 && typeof gain.gain.linearRampToValueAtTime === 'function') {
      gain.gain.setValueAtTime(0.0001, now);
      gain.gain.linearRampToValueAtTime(target, now + fade);
    } else {
      gain.gain.value = target;
    }
    source.connect(gain);
    gain.connect(this.musicBus!);
    source.start();
    return { name, source, gain };
  }

  private fadeOutMusic(channel: MusicChannel, fade: number): void {
    const ctx = this.ctx;
    if (!ctx) return;
    const now = ctx.currentTime;
    try {
      if (fade > 0.001 && typeof channel.gain.gain.linearRampToValueAtTime === 'function') {
        channel.gain.gain.setValueAtTime(channel.gain.gain.value || 1, now);
        channel.gain.gain.linearRampToValueAtTime(0.0001, now + fade);
        this.outgoing.push(channel);
        window.setTimeout(() => {
          try {
            channel.source.stop();
          } catch {
            // already stopped
          }
          this.outgoing = this.outgoing.filter((item) => item !== channel);
        }, Math.ceil(fade * 1000) + 20);
      } else {
        channel.source.stop();
      }
    } catch {
      // best-effort
    }
  }

  stopMusic(crossfade = 0.2): void {
    this.musicRequest += 1;
    if (!this.music) return;
    const channel = this.music;
    this.music = null;
    this.fadeOutMusic(channel, crossfade);
    this.emitState();
  }

  stopSfx(clip: string): void {
    const key = clip.trim().toLowerCase();
    if (key === 'music') {
      this.stopMusic(this.settings.crossfade);
      return;
    }
    for (let index = this.voices.length - 1; index >= 0; index -= 1) {
      if (key === '' || key === '*' || this.voices[index]?.clip.toLowerCase() === key) {
        this.stopVoice(index);
      }
    }
    this.emitState();
  }

  /** Keeps looping/one-shot spatial emitters in sync with Rust pan/volume. */
  syncEmitters(list: EmitterSoundState[]): void {
    if (!this.ctx || !this.unlocked || this.disposed || !this.sfxBus) return;
    const alive = new Set<number>();
    for (const item of list) {
      if (!item.clip || item.volume <= 0.001) continue;
      alive.add(item.id);
      let channel = this.emitters.get(item.id);
      if (channel && channel.clip !== item.clip) {
        this.stopEmitter(item.id);
        channel = undefined;
      }
      if (!channel) {
        const ctx = this.ctx;
        const gain = ctx.createGain();
        gain.gain.value = clampUnit(item.volume);
        const panner =
          typeof ctx.createStereoPanner === 'function'
            ? ctx.createStereoPanner()
            : null;
        if (panner) {
          panner.pan.value = Math.max(-1, Math.min(1, item.pan));
          gain.connect(panner);
          panner.connect(this.sfxBus);
        } else {
          gain.connect(this.sfxBus);
        }
        const created: EmitterChannel = {
          clip: item.clip,
          source: null,
          gain,
          panner: panner as StereoPannerNode,
          loop: item.loop,
          started: false,
        };
        this.emitters.set(item.id, created);
        const key = item.clip.toLowerCase();
        const start = (buffer: AudioBuffer) => {
          const current = this.emitters.get(item.id);
          if (!current || current.started || !this.ctx) return;
          try {
            const source = this.ctx.createBufferSource();
            source.buffer = buffer;
            source.loop = item.loop;
            if (item.loop) {
              source.loopStart = this.loopStartFor(buffer);
              source.loopEnd = this.loopEndFor(buffer);
            }
            source.connect(current.gain);
            source.onended = () => {
              if (this.emitters.get(item.id) === current) {
                current.started = false;
              }
            };
            source.start();
            current.source = source;
            current.started = true;
            this.emitState();
          } catch {
            // best-effort
          }
        };
        const cached = this.buffers.get(key);
        if (cached) start(cached);
        else {
          void this.bufferFor(item.clip).then((buffer) => {
            if (buffer) start(buffer);
          });
        }
      } else {
        try {
          channel.gain.gain.value = clampUnit(item.volume);
          if (channel.panner) {
            channel.panner.pan.value = Math.max(-1, Math.min(1, item.pan));
          }
        } catch {
          // ignore
        }
      }
    }
    for (const id of [...this.emitters.keys()]) {
      if (!alive.has(id)) this.stopEmitter(id);
    }
  }

  private stopEmitter(id: number): void {
    const channel = this.emitters.get(id);
    if (!channel) return;
    this.emitters.delete(id);
    try {
      channel.source?.stop();
    } catch {
      // already stopped
    }
    try {
      channel.gain.disconnect();
    } catch {
      // ignore
    }
  }

  debugState(): AudioDebugState {
    let context: AudioDebugState['context'] = 'unavailable';
    if (this.ctx) {
      const state = this.ctx.state;
      context =
        state === 'running' || state === 'suspended' || state === 'closed'
          ? state
          : 'unavailable';
    }
    const muted = this.blurred && this.settings.mutedOnBlur;
    return {
      context,
      unlocked: this.unlocked,
      blurred: this.blurred,
      music: this.music?.name ?? '',
      voices: this.voices.length,
      emitters: this.emitters.size,
      buses: {
        master: busGain(this.settings.masterVolume, 1, muted),
        music: clampUnit(this.settings.musicVolume, 0.8),
        sfx: clampUnit(this.settings.sfxVolume, 0.9),
        ui: clampUnit(this.settings.uiVolume, 0.8),
      },
    };
  }

  dispose(): void {
    this.disposed = true;
    if (typeof window !== 'undefined') {
      if (this.onBlurListener) window.removeEventListener('blur', this.onBlurListener);
      if (this.onFocusListener) window.removeEventListener('focus', this.onFocusListener);
    }
    this.onBlurListener = null;
    this.onFocusListener = null;
    for (const id of [...this.emitters.keys()]) this.stopEmitter(id);
    for (let index = this.voices.length - 1; index >= 0; index -= 1) this.stopVoice(index);
    if (this.music) {
      try {
        this.music.source.stop();
      } catch {
        // ignore
      }
      this.music = null;
    }
    for (const channel of this.outgoing) {
      try {
        channel.source.stop();
      } catch {
        // ignore
      }
    }
    this.outgoing = [];
    if (this.ctx) {
      try {
        void this.ctx.close();
      } catch {
        // ignore
      }
      this.ctx = null;
    }
  }
}
