import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  DEFAULT_PROVIDER,
  deleteApiKey,
  estimateCost,
  keyStorageMode,
  loadApiKey,
  saveApiKey,
  validateProvider,
  type PlanResponse,
} from './agent';

interface AgentExports {
  memory: WebAssembly.Memory;
  pixia_agent_alloc: (len: number) => number;
  pixia_agent_free: (ptr: number, len: number) => void;
  pixia_agent_plan: (ptr: number, len: number) => number;
  pixia_agent_tool: (ptr: number, len: number) => number;
}

function loadAgentWasm(): AgentExports {
  const bytes = readFileSync(join(process.cwd(), 'src/lib/wasm/pixia_agent.wasm'));
  const module = new WebAssembly.Module(bytes);
  const instance = new WebAssembly.Instance(module, {});
  return instance.exports as unknown as AgentExports;
}

function call(wasm: AgentExports, fn: 'pixia_agent_plan' | 'pixia_agent_tool', request: unknown): PlanResponse {
  const input = new TextEncoder().encode(JSON.stringify(request));
  const inPtr = wasm.pixia_agent_alloc(input.length);
  new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
  const outPtr = wasm[fn](inPtr, input.length);
  const view = new DataView(wasm.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, outPtr + 4, length));
  wasm.pixia_agent_free(outPtr, 4 + length);
  return JSON.parse(text) as PlanResponse;
}

describe('agent wasm planner', () => {
  const template = JSON.parse(
    readFileSync(join(process.cwd(), 'templates/platformer/project.json'), 'utf8'),
  );

  it('builds a Persian coin + enemy request as typed Command Bus steps', () => {
    const wasm = loadAgentWasm();
    const response = call(wasm, 'pixia_agent_plan', {
      project: template,
      text: 'یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن',
      lang: 'fa',
    });
    expect(response.ok).toBe(true);
    const createSteps = response.steps.filter((step) => step.tool === 'create_entity');
    expect(createSteps.length).toBe(4);
    expect(createSteps.every((step) => step.commands[0]?.type === 'createEntity')).toBe(true);
    expect(response.steps.some((step) => step.tool === 'run_playtest')).toBe(true);
    expect(response.steps.some((step) => step.tool === 'screenshot')).toBe(true);
  });

  it('refuses destructive tool calls without a confirmation flag and preview', () => {
    const wasm = loadAgentWasm();
    const response = call(wasm, 'pixia_agent_tool', {
      project: template,
      tool: 'delete_entity',
      args: { entity: 'Slime' },
      lang: 'en',
    });
    expect(response.ok).toBe(true);
    const step = response.steps[0]!;
    expect(step.requiresConfirm).toBe(true);
    expect(step.previewEn).toContain('Slime');
    expect(step.previewFa).toContain('Slime');
  });

  it('has no unknown shell/filesystem/network tools', () => {
    const wasm = loadAgentWasm();
    for (const tool of ['shell', 'write_file', 'fetch_url']) {
      const response = call(wasm, 'pixia_agent_tool', {
        project: template,
        tool,
        args: {},
        lang: 'en',
      });
      expect(response.ok).toBe(false);
      expect(response.steps).toEqual([]);
    }
  });
});

describe('agent provider safety and key storage', () => {
  it('requires HTTPS provider endpoints and non-empty model', () => {
    expect(validateProvider(DEFAULT_PROVIDER)).toBeNull();
    expect(validateProvider({ ...DEFAULT_PROVIDER, baseUrl: 'http://example.com/v1' })).toMatch(
      /HTTPS/,
    );
    expect(validateProvider({ ...DEFAULT_PROVIDER, baseUrl: 'not a url' })).not.toBeNull();
    expect(validateProvider({ ...DEFAULT_PROVIDER, model: '  ' })).not.toBeNull();
    expect(validateProvider({ ...DEFAULT_PROVIDER, costCapUsd: -1 })).not.toBeNull();
  });

  it('estimates per-session cost from token usage', () => {
    const cost = estimateCost(
      { ...DEFAULT_PROVIDER, inputPerMillion: 1, outputPerMillion: 2 },
      1_000_000,
      500_000,
    );
    expect(cost).toBeCloseTo(2.0, 6);
  });

  it('keeps keys in session memory outside the desktop shell and clears them', async () => {
    expect(keyStorageMode()).toBe('session-memory');
    await saveApiKey('default', 'sk-test-value');
    expect(await loadApiKey('default')).toBe('sk-test-value');
    await deleteApiKey('default');
    expect(await loadApiKey('default')).toBe('');
    // Saving empty also deletes.
    await saveApiKey('default', 'sk-another');
    await saveApiKey('default', '   ');
    expect(await loadApiKey('default')).toBe('');
  });
});
