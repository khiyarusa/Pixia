import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { wavDataRange, wavPeaks } from './waveform';
import { SYNTH_PRESETS, bytesToBase64 } from './audioSynth';

describe('WAV waveform parsing', () => {
  it('extracts real peaks from a committed CC0 WAV clip', () => {
    const bytes = new Uint8Array(
      readFileSync(join(process.cwd(), 'assets-cc0/pixia-original/audio/coin.wav')),
    );
    const range = wavDataRange(bytes);
    expect(range).not.toBeNull();
    expect(range!.length).toBeGreaterThan(1000);
    const parsed = wavPeaks(bytes, 64);
    expect(parsed.channels).toBe(1);
    expect(parsed.sampleRate).toBe(22_050);
    expect(parsed.frames).toBeGreaterThan(1000);
    expect(parsed.peaks).toHaveLength(64);
    expect(Math.max(...parsed.peaks)).toBeGreaterThan(0.1);
    expect(Math.max(...parsed.peaks)).toBeLessThanOrEqual(1);
  });

  it('rejects malformed buffers without throwing', () => {
    expect(wavPeaks(new Uint8Array(0), 32).peaks).toEqual([]);
    expect(wavPeaks(new Uint8Array(64), 32).peaks).toEqual([]);
  });
});

describe('Rust SFX synth WASM bridge', () => {
  it('renders deterministic WAV bytes for presets and pitch changes', async () => {
    const bytes = new Uint8Array(
      readFileSync(join(process.cwd(), 'src/lib/wasm/pixia_audio.wasm')),
    );
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const wasm = instance.exports as unknown as {
      memory: WebAssembly.Memory;
      pixia_audio_abi_version: () => number;
      pixia_audio_preset_count: () => number;
      pixia_audio_synth: (
        preset: number,
        pitch: number,
        length: number,
        sampleRate: number,
      ) => number;
      pixia_audio_free: (ptr: number, len: number) => void;
    };
    expect(wasm.pixia_audio_abi_version()).toBe(1);
    expect(wasm.pixia_audio_preset_count()).toBe(SYNTH_PRESETS.length);
    const render = (preset: number, pitch: number, length: number): Uint8Array => {
      const ptr = wasm.pixia_audio_synth(preset, pitch, length, 22_050);
      const view = new DataView(wasm.memory.buffer);
      const len = view.getUint32(ptr, true);
      const out = new Uint8Array(wasm.memory.buffer, ptr + 4, len).slice();
      wasm.pixia_audio_free(ptr, 4 + len);
      return out;
    };
    const coinA = render(1, 1, 0.2);
    const coinB = render(1, 1, 0.2);
    expect(coinA).toEqual(coinB);
    expect(new TextDecoder().decode(coinA.subarray(0, 4))).toBe('RIFF');
    expect(new TextDecoder().decode(coinA.subarray(8, 12))).toBe('WAVE');
    expect(coinA.length).toBe(44 + Math.round(0.2 * 22_050) * 2);
    const high = render(1, 1.5, 0.2);
    expect(high.length).toBe(coinA.length);
    expect(high).not.toEqual(coinA);
    expect(bytesToBase64(coinA).length).toBeGreaterThan(100);
    const decoded = wavPeaks(coinA, 32);
    expect(decoded.frames).toBe(Math.round(0.2 * 22_050));
    expect(Math.max(...decoded.peaks)).toBeGreaterThan(0.2);
  });
});
