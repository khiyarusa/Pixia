import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  ACTION_DOWN,
  ACTION_JUMP,
  ACTION_LEFT,
  ACTION_RIGHT,
  ACTION_RUN,
  ACTION_UP,
  RUNTIME_ABI_VERSION,
  runtimeControlMask,
} from './runtime';

interface RuntimeExports {
  memory: WebAssembly.Memory;
  pixia_abi_version: () => number;
  pixia_tick_hz: () => number;
  pixia_alloc: (len: number) => number;
  pixia_free: (ptr: number, len: number) => void;
  pixia_runtime_compile: (ptr: number, len: number) => number;
  pixia_runtime_set_input: (mask: number) => void;
  pixia_runtime_step: () => number;
  pixia_runtime_tick_count: () => number;
  pixia_runtime_tick_hash: () => number;
  pixia_runtime_state_ptr: () => number;
  pixia_runtime_state_len: () => number;
}

interface TickFixture {
  seed: number;
  assetSizes: Array<{ id: number; width: number; height: number }>;
  inputs: number[];
  expectedHash: number;
  expectedTickCount: number;
  expectedHeroX: number;
  expectedHeroY: number;
}

describe('runtime input map', () => {
  it('maps keyboard codes to the shared action bitmask', () => {
    expect(runtimeControlMask(new Set(['KeyA']))).toBe(ACTION_LEFT);
    expect(runtimeControlMask(new Set(['ArrowRight']))).toBe(ACTION_RIGHT);
    expect(runtimeControlMask(new Set(['KeyW']))).toBe(ACTION_UP | ACTION_JUMP);
    expect(runtimeControlMask(new Set(['KeyS']))).toBe(ACTION_DOWN);
    expect(runtimeControlMask(new Set(['Space']))).toBe(ACTION_JUMP);
    expect(runtimeControlMask(new Set(['ShiftLeft', 'ArrowRight']))).toBe(
      ACTION_RIGHT | ACTION_RUN,
    );
    expect(runtimeControlMask(new Set(['KeyQ']))).toBe(0);
  });
});

describe('browser WASM runtime core', () => {
  it('reproduces the native tick hash fixture deterministically', async () => {
    const wasmPath = join(process.cwd(), 'src/lib/wasm/pixia_runtime.wasm');
    const bytes = readFileSync(wasmPath);
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const wasm = instance.exports as unknown as RuntimeExports;
    expect(wasm.pixia_abi_version()).toBe(RUNTIME_ABI_VERSION);
    expect(wasm.pixia_tick_hz()).toBe(60);

    const project = JSON.parse(
      readFileSync(
        join(process.cwd(), 'crates/pixia-ir/tests/fixtures/project.v1.json'),
        'utf8',
      ),
    ) as unknown;
    const fixture = JSON.parse(
      readFileSync(
        join(process.cwd(), 'crates/pixia-runtime-wasm/tests/fixtures/tick_hash.json'),
        'utf8',
      ),
    ) as TickFixture;
    const request = new TextEncoder().encode(
      JSON.stringify({ project, sizes: fixture.assetSizes, seed: fixture.seed }),
    );
    const inPtr = wasm.pixia_alloc(request.length);
    new Uint8Array(wasm.memory.buffer, inPtr, request.length).set(request);
    const outPtr = wasm.pixia_runtime_compile(inPtr, request.length);
    const view = new DataView(wasm.memory.buffer);
    const length = view.getUint32(outPtr, true);
    const payload = new Uint8Array(wasm.memory.buffer, outPtr + 4, length);
    const response = JSON.parse(new TextDecoder().decode(payload)) as {
      ok: boolean;
      error?: { code: string; message: string };
    };
    wasm.pixia_free(outPtr, 4 + length);
    expect(response.ok, response.error?.message ?? 'compile failed').toBe(true);

    const statePtr = wasm.pixia_runtime_state_ptr();
    const stateLen = wasm.pixia_runtime_state_len();
    expect(stateLen).toBe(16);
    for (const input of fixture.inputs) {
      wasm.pixia_runtime_set_input(input);
      wasm.pixia_runtime_step();
    }
    expect(wasm.pixia_runtime_tick_count()).toBe(fixture.expectedTickCount);
    expect(wasm.pixia_runtime_tick_hash() >>> 0).toBe(fixture.expectedHash >>> 0);
    const state = new Float32Array(wasm.memory.buffer, statePtr, stateLen);
    expect(state[1]).toBeCloseTo(fixture.expectedHeroX, 3);
    expect(state[2]).toBeCloseTo(fixture.expectedHeroY, 3);
  });
});
