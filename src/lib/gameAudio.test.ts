import { afterEach, describe, expect, it } from 'vitest';
import {
  GameAudio,
  MAX_SFX_VOICES,
  busGain,
  defaultAudioBusSettings,
  nextVoiceToEvict,
} from './gameAudio';

class MockGain {
  gain = {
    value: 1,
    setValueAtTime: (value: number) => {
      this.gain.value = value;
    },
    linearRampToValueAtTime: (value: number) => {
      this.gain.value = value;
    },
  };
  connect() {}
  disconnect() {}
}

class MockSource {
  buffer: { duration: number } | null = null;
  loop = false;
  loopStart = 0;
  loopEnd = 0;
  onended: (() => void) | null = null;
  stopped = false;
  connect() {}
  start() {}
  stop() {
    this.stopped = true;
    this.onended?.();
  }
}

class MockPanner {
  pan = { value: 0 };
  connect() {}
}

class MockCompressor {
  threshold = { value: 0 };
  knee = { value: 0 };
  ratio = { value: 0 };
  attack = { value: 0 };
  release = { value: 0 };
  connect() {}
}

class MockAudioContext {
  state = 'running';
  currentTime = 0;
  destination = {};
  sources: MockSource[] = [];
  gains: MockGain[] = [];
  createGain() {
    const node = new MockGain();
    this.gains.push(node);
    return node;
  }
  createBufferSource() {
    const node = new MockSource();
    this.sources.push(node);
    return node;
  }
  createStereoPanner() {
    return new MockPanner();
  }
  createDynamicsCompressor() {
    return new MockCompressor();
  }
  resume() {
    return Promise.resolve();
  }
  close() {
    this.state = 'closed';
    return Promise.resolve();
  }
  decodeAudioData() {
    return Promise.reject(new Error('not used'));
  }
}

const listeners = new Map<string, Array<() => void>>();
const mockWindow = {
  AudioContext: MockAudioContext,
  addEventListener: (name: string, listener: () => void) => {
    const list = listeners.get(name) ?? [];
    list.push(listener);
    listeners.set(name, list);
  },
  removeEventListener: (name: string, listener: () => void) => {
    listeners.set(
      name,
      (listeners.get(name) ?? []).filter((item) => item !== listener),
    );
  },
  setTimeout: globalThis.setTimeout.bind(globalThis),
};

function installWindow(): void {
  listeners.clear();
  (globalThis as unknown as { window: unknown }).window = mockWindow;
}

function fakeBuffer(duration = 2): AudioBuffer {
  return { duration } as AudioBuffer;
}

async function flush(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
}

afterEach(() => {
  delete (globalThis as unknown as { window?: unknown }).window;
});

describe('audio bus math', () => {
  it('clamps bus gains and mutes on blur', () => {
    expect(busGain(0.8, 1, false)).toBeCloseTo(0.8);
    expect(busGain(0.8, 0.5, false)).toBeCloseTo(0.4);
    expect(busGain(0.8, 1, true)).toBe(0);
    expect(busGain(9, 1, false)).toBe(1);
    expect(nextVoiceToEvict(31)).toBe(-1);
    expect(nextVoiceToEvict(32)).toBe(0);
  });
});

describe('GameAudio WebAudio graph', () => {
  it('unocks from a gesture and applies persisted bus volumes', () => {
    installWindow();
    const audio = new GameAudio(
      { ...defaultAudioBusSettings(), masterVolume: 0.7, musicVolume: 0.5, sfxVolume: 0.4, uiVolume: 0.3 },
      () => undefined,
    );
    expect(audio.debugState().context).toBe('unavailable');
    audio.unlock();
    const state = audio.debugState();
    expect(state.unlocked).toBe(true);
    expect(state.context).toBe('running');
    expect(state.buses.master).toBeCloseTo(0.7);
    expect(state.buses.music).toBeCloseTo(0.5);
    expect(state.buses.sfx).toBeCloseTo(0.4);
    expect(state.buses.ui).toBeCloseTo(0.3);
    audio.updateSettings({ ...defaultAudioBusSettings(), masterVolume: 0.2 });
    expect(audio.debugState().buses.master).toBeCloseTo(0.2);
    audio.dispose();
  });

  it('pools SFX voices at the cap of 32 and evicts the oldest', () => {
    installWindow();
    const audio = new GameAudio(defaultAudioBusSettings(), () => undefined);
    audio.unlock();
    audio.registerBuffer('coin', fakeBuffer(0.2));
    for (let i = 0; i < 45; i += 1) audio.playSfx('coin', 0.5, 0);
    const state = audio.debugState();
    expect(state.voices).toBe(MAX_SFX_VOICES);
    expect(state.voices).toBe(32);
    audio.dispose();
  });

  it('crossfades music and never restarts the same clip', async () => {
    installWindow();
    const audio = new GameAudio(defaultAudioBusSettings(), () => undefined);
    audio.unlock();
    audio.registerBuffer('music', fakeBuffer(3));
    audio.registerBuffer('level2', fakeBuffer(2));
    audio.playMusic('music', 0.5);
    await flush();
    expect(audio.debugState().music).toBe('music');
    audio.playMusic('music', 0.5);
    await flush();
    expect(audio.debugState().music).toBe('music');
    audio.playMusic('level2', 0.5);
    await flush();
    expect(audio.debugState().music).toBe('level2');
    audio.playMusic('level2', 0.5);
    await flush();
    expect(audio.debugState().music).toBe('level2');
    audio.stopSfx('level2');
    audio.stopMusic(0);
    expect(audio.debugState().music).toBe('');
    audio.dispose();
  });

  it('mutes on blur and resumes on focus when enabled', () => {
    installWindow();
    const audio = new GameAudio(
      { ...defaultAudioBusSettings(), masterVolume: 0.9, mutedOnBlur: true },
      () => undefined,
    );
    audio.unlock();
    expect(audio.debugState().buses.master).toBeCloseTo(0.9);
    for (const listener of listeners.get('blur') ?? []) listener();
    expect(audio.debugState().buses.master).toBe(0);
    for (const listener of listeners.get('focus') ?? []) listener();
    expect(audio.debugState().buses.master).toBeCloseTo(0.9);
    audio.dispose();
  });

  it('stops matching sfx on stopSfx and tracks spatial emitters', async () => {
    installWindow();
    const audio = new GameAudio(defaultAudioBusSettings(), () => undefined);
    audio.unlock();
    audio.registerBuffer('coin', fakeBuffer(1));
    audio.playSfx('coin', 0.6, -0.5);
    expect(audio.debugState().voices).toBe(1);
    audio.stopSfx('coin');
    expect(audio.debugState().voices).toBe(0);
    audio.syncEmitters([{ id: 7, clip: 'coin', volume: 0.4, pan: 0.5, loop: true }]);
    await flush();
    expect(audio.debugState().emitters).toBe(1);
    audio.syncEmitters([]);
    expect(audio.debugState().emitters).toBe(0);
    audio.dispose();
  });
});
