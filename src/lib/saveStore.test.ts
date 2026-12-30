// Stage 28 shell save transport tests: slot metadata, corrupt-slot recovery
// order (backup -> autosave -> other slot), lifecycle and stored bytes.
import { describe, expect, it } from 'vitest';
import { GameSaveStore, memoryBackend, readSaveMeta } from './saveStore';

function validSave(slot: number, scene: string, extra: Record<string, unknown> = {}): string {
  return JSON.stringify({
    saveVersion: 2,
    slot,
    timestampMs: 1700000000000 + slot,
    sceneName: scene,
    thumbnail: 'data:image/png;base64,AAAA',
    checkpoint: false,
    ...extra,
  });
}

describe('GameSaveStore', () => {
  it('writes slots with backup copies and reads metadata', async () => {
    const store = new GameSaveStore(memoryBackend(), 'game');
    await store.writeSlot(1, validSave(1, 'Village'));
    await store.writeSlot(1, validSave(1, 'Vault'));
    expect(await store.readSlot(1)).toContain('Vault');
    expect(await store.readBackup(1)).toContain('Village');
    const meta = readSaveMeta((await store.readSlot(1)) ?? '');
    expect(meta?.sceneName).toBe('Vault');
    expect(meta?.thumbnail).toContain('data:image/png');
    const slots = await store.listSlots(3);
    expect(slots).toHaveLength(3);
    expect(slots[0]?.meta?.sceneName).toBe('Vault');
    expect(slots[1]?.raw).toBeNull();
    await store.removeSlot(1);
    expect(await store.readSlot(1)).toBeNull();
  });

  it('recovers corrupt saves from backup, then autosave, then another slot', async () => {
    const backend = memoryBackend();
    const store = new GameSaveStore(backend, 'game');
    let imported = 0;
    const importer = (raw: string): number => {
      imported += 1;
      try {
        const value = JSON.parse(raw) as { saveVersion?: number };
        if (value.saveVersion !== 2) return 0;
        return raw.includes('legacy') ? 2 : 1;
      } catch {
        return 0;
      }
    };

    // Backup fallback: good backup, corrupt current.
    await store.writeSlot(1, validSave(1, 'Old'));
    await store.writeSlot(1, validSave(1, 'Current'));
    await backend.write('slot.1', '{broken');
    const fromBackup = await store.loadWithRecovery(1, 3, importer);
    expect(fromBackup).toMatchObject({ ok: true, source: 'backup', slot: 1 });
    expect(await store.readSlot(1)).toContain('Old');

    // Autosave fallback when both slot and backup are corrupt.
    await store.writeAutosave(validSave(0, 'Checkpoint', { checkpoint: true }));
    await backend.write('slot.1', '{broken');
    await backend.write('slot.1.bak', '{also broken');
    const fromAuto = await store.loadWithRecovery(1, 3, importer);
    expect(fromAuto).toMatchObject({ ok: true, source: 'autosave' });

    // Other healthy slot fallback.
    await backend.remove('autosave');
    await store.writeSlot(2, validSave(2, 'Second'));
    const fromOther = await store.loadWithRecovery(1, 3, importer);
    expect(fromOther).toMatchObject({ ok: true, source: 'other', slot: 2 });

    // Everything corrupt: plain corrupt outcome, importer tried each candidate.
    await backend.write('slot.2', '{nope');
    const corrupt = await store.loadWithRecovery(1, 3, importer);
    expect(corrupt).toMatchObject({ ok: false, source: 'corrupt' });
    expect(imported).toBeGreaterThanOrEqual(5);
    expect(await store.loadWithRecovery(3, 3, importer)).toMatchObject({
      ok: false,
      source: 'empty',
    });
  });

  it('migrates legacy saves and rejects invalid metadata', async () => {
    const store = new GameSaveStore(memoryBackend(), 'game');
    await store.writeSlot(1, JSON.stringify({ saveVersion: 1, variables: [] }));
    const result = await store.loadWithRecovery(1, 3, (raw) =>
      raw.includes('"saveVersion":1') ? 2 : 0,
    );
    expect(result).toMatchObject({ ok: true, migrated: true, source: 'slot' });
    expect(readSaveMeta('{bad')).toBeNull();
    expect(readSaveMeta('[]')).toBeNull();
    expect(readSaveMeta(JSON.stringify({ saveVersion: 9 }))).toBeNull();
    expect(readSaveMeta(JSON.stringify({ saveVersion: 1 }))?.saveVersion).toBe(1);
  });

  it('persists the persistent-variable profile', async () => {
    const store = new GameSaveStore(memoryBackend(), 'game');
    expect(await store.readPersist()).toBeNull();
    await store.writePersist('{"variables":[{"name":"stars","value":{"type":"number","value":2}}]}');
    expect(await store.readPersist()).toContain('stars');
  });
});
