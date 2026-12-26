// Unified core bridge: desktop Tauri shell or browser-preview WASM build of the
// exact same Rust Command Bus. No TypeScript data model owns project truth.
import { invoke } from '@tauri-apps/api/core';
import wasmUrl from './wasm/pixia_core.wasm?url';
import {
  isCoreResponseDto,
  type ActorDto,
  type CommandDto,
  type CoreRequestDto,
  type CoreResponseDto,
  type SessionSnapshotDto,
} from './bridge';

interface WasmExports {
  memory: WebAssembly.Memory;
  pixia_alloc: (len: number) => number;
  pixia_free: (ptr: number, len: number) => void;
  pixia_core_call: (ptr: number, len: number) => number;
}

let wasmPromise: Promise<WasmExports> | null = null;

function hasTauriHost(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function loadWasm(): Promise<WasmExports> {
  if (!wasmPromise) {
    wasmPromise = (async () => {
      const response = await fetch(wasmUrl);
      if (!response.ok) {
        throw new Error(`WASM core failed to load (${response.status})`);
      }
      const bytes = await response.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes, {});
      return instance.exports as unknown as WasmExports;
    })().catch((error: unknown) => {
      wasmPromise = null;
      throw error;
    });
  }
  return wasmPromise;
}

async function wasmCall(request: CoreRequestDto): Promise<CoreResponseDto> {
  const core = await loadWasm();
  const encoder = new TextEncoder();
  const input = encoder.encode(JSON.stringify(request));
  const inPtr = core.pixia_alloc(input.length);
  new Uint8Array(core.memory.buffer, inPtr, input.length).set(input);
  const outPtr = core.pixia_core_call(inPtr, input.length);
  const view = new DataView(core.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const payload = new Uint8Array(core.memory.buffer, outPtr + 4, length);
  const text = new TextDecoder().decode(payload);
  core.pixia_free(outPtr, 4 + length);
  const parsed: unknown = JSON.parse(text);
  if (!isCoreResponseDto(parsed)) {
    throw new Error('Core returned an invalid typed response');
  }
  return parsed;
}

export async function coreCall(request: CoreRequestDto): Promise<CoreResponseDto> {
  if (hasTauriHost()) {
    const response = await invoke<CoreResponseDto>('core_call', { request });
    if (!isCoreResponseDto(response)) {
      throw new Error('Tauri core returned an invalid typed response');
    }
    return response;
  }
  return wasmCall(request);
}

function requireSnapshot(response: CoreResponseDto): SessionSnapshotDto {
  if (!response.ok || !response.snapshot) {
    const message = response.error
      ? `${response.error.code}: ${response.error.message}`
      : 'core returned no snapshot';
    throw new Error(message);
  }
  return response.snapshot;
}

export async function coreNewProject(name: string): Promise<SessionSnapshotDto> {
  return requireSnapshot(await coreCall({ method: 'newProject', name }));
}

export async function coreNewTemplate(name: string): Promise<SessionSnapshotDto> {
  return requireSnapshot(await coreCall({ method: 'newTemplateProject', name }));
}

export async function coreSnapshot(): Promise<SessionSnapshotDto> {
  return requireSnapshot(await coreCall({ method: 'snapshot' }));
}

export async function coreApply(
  commands: CommandDto[],
  options: {
    actor?: ActorDto;
    labelFa?: string;
    labelEn?: string;
  } = {},
): Promise<SessionSnapshotDto> {
  return requireSnapshot(
    await coreCall({
      method: 'applyCommands',
      actor: options.actor ?? 'user',
      commands,
      labelFa: options.labelFa,
      labelEn: options.labelEn,
    }),
  );
}

export async function coreUndo(): Promise<SessionSnapshotDto> {
  return requireSnapshot(await coreCall({ method: 'undo' }));
}

export async function coreRedo(): Promise<SessionSnapshotDto> {
  return requireSnapshot(await coreCall({ method: 'redo' }));
}

export async function corePlaceEntity(
  scene: number,
  name: string,
  assetId: number,
  x: number,
  y: number,
  scale: number,
): Promise<SessionSnapshotDto> {
  return requireSnapshot(
    await coreCall({
      method: 'placeEntity',
      scene,
      name,
      assetId,
      x,
      y,
      scale,
    }),
  );
}
