// Browser bridge to the Rust `pixia_audio.wasm` deterministic SFX synth.
import audioWasmUrl from './wasm/pixia_audio.wasm?url';
import type { SynthPresetId } from './i18n';

export const SYNTH_PRESETS: readonly SynthPresetId[] = [
  'jump',
  'coin',
  'hit',
  'explosion',
  'powerup',
  'laser',
  'click',
  'step',
  'checkpoint',
  'select',
];

interface SynthWasmExports {
  memory: WebAssembly.Memory;
  pixia_audio_abi_version: () => number;
  pixia_audio_preset_count: () => number;
  pixia_audio_synth: (preset: number, pitch: number, length: number, sampleRate: number) => number;
  pixia_audio_free: (ptr: number, len: number) => void;
}

export const AUDIO_WASM_ABI = 1;
let wasmPromise: Promise<SynthWasmExports> | null = null;

async function loadSynthWasm(): Promise<SynthWasmExports> {
  if (!wasmPromise) {
    wasmPromise = (async () => {
      const response = await fetch(audioWasmUrl);
      if (!response.ok) throw new Error(`Audio WASM failed to load (${response.status})`);
      const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
      const exports = instance.exports as unknown as SynthWasmExports;
      if (exports.pixia_audio_abi_version() !== AUDIO_WASM_ABI) {
        throw new Error('Audio WASM ABI mismatch');
      }
      return exports;
    })().catch((error: unknown) => {
      wasmPromise = null;
      throw error;
    });
  }
  return wasmPromise;
}

export async function synthPresetWav(
  preset: SynthPresetId,
  pitch: number,
  length: number,
  sampleRate = 44_100,
): Promise<Uint8Array> {
  const index = SYNTH_PRESETS.indexOf(preset);
  const wasm = await loadSynthWasm();
  const ptr = wasm.pixia_audio_synth(index >= 0 ? index : 0, pitch, length, sampleRate);
  const view = new DataView(wasm.memory.buffer);
  const len = view.getUint32(ptr, true);
  const bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len).slice();
  wasm.pixia_audio_free(ptr, 4 + len);
  return bytes;
}

export function bytesToBase64(bytes: Uint8Array): string {
  let binary = '';
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}
