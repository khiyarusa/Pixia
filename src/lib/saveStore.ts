// Stage 28: shell-side save transport. The store owns bytes and slots only;
// save versioning, simulation state and validation all live in the Rust
// runtime (pixia_runtime_save_import). Desktop shells write files under the
// app config directory through game_save_* commands; browsers use IndexedDB
// with a localStorage fallback.
import type { GameSaveMeta } from './bridge';

export interface SaveBackend {
  read(key: string): Promise<string | null>;
  write(key: string, value: string): Promise<void>;
  remove(key: string): Promise<void>;
}

export type SaveLoadSource = 'slot' | 'backup' | 'autosave' | 'other' | 'empty' | 'corrupt';

export interface SaveLoadResult {
  ok: boolean;
  source: SaveLoadSource;
  migrated: boolean;
  slot: number;
}

export interface SaveSlotView {
  slot: number;
  raw: string | null;
  meta: GameSaveMeta | null;
  corrupt: boolean;
}

const IDB_NAME = 'pixia-saves';
const IDB_STORE = 'entries';
const LOCAL_PREFIX = 'pixia.game.';

interface TauriInvoke {
  invoke: (command: string, args: Record<string, unknown>) => Promise<unknown>;
}

function tauriInvoke(): TauriInvoke['invoke'] | null {
  if (typeof window === 'undefined') return null;
  const internals = (window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
  if (!internals) return null;
  const api = (window as unknown as { __TAURI__?: { core?: TauriInvoke } }).__TAURI__;
  if (api?.core?.invoke) return api.core.invoke;
  return async (command, args) => {
    const mod = await import('@tauri-apps/api/core');
    return mod.invoke(command, args);
  };
}

function localStorageBackend(scope: string): SaveBackend | null {
  if (typeof window === 'undefined' || typeof window.localStorage === 'undefined') return null;
  const prefix = `${LOCAL_PREFIX}${scope}.`;
  return {
    async read(key) {
      try {
        return window.localStorage.getItem(`${prefix}${key}`);
      } catch {
        return null;
      }
    },
    async write(key, value) {
      try {
        window.localStorage.setItem(`${prefix}${key}`, value);
      } catch {
        // Quota or private mode: saves stay session-only; the caller shows the plain error.
        throw new Error('save storage is full or unavailable');
      }
    },
    async remove(key) {
      try {
        window.localStorage.removeItem(`${prefix}${key}`);
      } catch {
        // Ignore removal failures in restricted browsers.
      }
    },
  };
}

function indexedDbBackend(scope: string): SaveBackend | null {
  if (typeof indexedDB === 'undefined') return null;
  const prefix = `${LOCAL_PREFIX}${scope}.`;
  const open = (): Promise<IDBDatabase> =>
    new Promise((resolve, reject) => {
      const request = indexedDB.open(IDB_NAME, 1);
      request.onupgradeneeded = () => {
        const db = request.result;
        if (!db.objectStoreNames.contains(IDB_STORE)) db.createObjectStore(IDB_STORE);
      };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error ?? new Error('indexeddb open failed'));
    });
  const run = async <T>(
    mode: IDBTransactionMode,
    action: (store: IDBObjectStore) => IDBRequest<T>,
  ): Promise<T> => {
    const db = await open();
    try {
      return await new Promise<T>((resolve, reject) => {
        const tx = db.transaction(IDB_STORE, mode);
        const request = action(tx.objectStore(IDB_STORE));
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('indexeddb request failed'));
      });
    } finally {
      db.close();
    }
  };
  return {
    async read(key) {
      try {
        const value = await run<unknown>('readonly', (store) => store.get(`${prefix}${key}`));
        return typeof value === 'string' ? value : null;
      } catch {
        return null;
      }
    },
    async write(key, value) {
      await run('readwrite', (store) => store.put(value, `${prefix}${key}`));
    },
    async remove(key) {
      try {
        await run('readwrite', (store) => store.delete(`${prefix}${key}`));
      } catch {
        // Removal is best-effort.
      }
    },
  };
}

/** Picks desktop file storage, then IndexedDB, then localStorage. */
export function createSaveBackend(scope: string): SaveBackend {
  const invoke = tauriInvoke();
  if (invoke) {
    return {
      async read(key) {
        const value = await invoke('game_save_read', { scope, key });
        return typeof value === 'string' ? value : null;
      },
      async write(key, value) {
        await invoke('game_save_write', { scope, key, content: value });
      },
      async remove(key) {
        await invoke('game_save_remove', { scope, key });
      },
    };
  }
  return indexedDbBackend(scope) ?? localStorageBackend(scope) ?? memoryBackend();
}

export function memoryBackend(): SaveBackend {
  const map = new Map<string, string>();
  return {
    async read(key) {
      return map.get(key) ?? null;
    },
    async write(key, value) {
      map.set(key, value);
    },
    async remove(key) {
      map.delete(key);
    },
  };
}

/** Extracts metadata for slot cards; corrupt JSON yields null. */
export function readSaveMeta(raw: string): GameSaveMeta | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
    const value = parsed as Record<string, unknown>;
    const version = typeof value.saveVersion === 'number' ? value.saveVersion : 1;
    if (version !== 1 && version !== 2) return null;
    const slot = typeof value.slot === 'number' ? value.slot : 0;
    const timestampMs = typeof value.timestampMs === 'number' ? value.timestampMs : 0;
    const sceneName = typeof value.sceneName === 'string' ? value.sceneName : '';
    const thumbnail =
      typeof value.thumbnail === 'string' && value.thumbnail.startsWith('data:image/')
        ? value.thumbnail
        : null;
    const checkpoint = value.checkpoint === true;
    return { saveVersion: version, slot, timestampMs, sceneName, thumbnail, checkpoint };
  } catch {
    return null;
  }
}

/** One game's save slots + autosave + persistent variable profile. */
export class GameSaveStore {
  constructor(
    private readonly backend: SaveBackend,
    private readonly scope: string,
  ) {}

  private slotKey(slot: number): string {
    return `slot.${slot}`;
  }

  readSlot(slot: number): Promise<string | null> {
    return this.backend.read(this.slotKey(slot));
  }

  readBackup(slot: number): Promise<string | null> {
    return this.backend.read(`${this.slotKey(slot)}.bak`);
  }

  async writeSlot(slot: number, raw: string): Promise<void> {
    const key = this.slotKey(slot);
    const previous = await this.backend.read(key);
    if (previous !== null && previous !== raw) {
      await this.backend.write(`${key}.bak`, previous);
    }
    await this.backend.write(key, raw);
  }

  removeSlot(slot: number): Promise<void> {
    return this.backend.remove(this.slotKey(slot));
  }

  readAutosave(): Promise<string | null> {
    return this.backend.read('autosave');
  }

  async writeAutosave(raw: string): Promise<void> {
    const previous = await this.backend.read('autosave');
    if (previous !== null && previous !== raw) {
      await this.backend.write('autosave.bak', previous);
    }
    await this.backend.write('autosave', raw);
  }

  readPersist(): Promise<string | null> {
    return this.backend.read('persist');
  }

  writePersist(json: string): Promise<void> {
    return this.backend.write('persist', json);
  }

  async listSlots(slotCount: number): Promise<SaveSlotView[]> {
    const views: SaveSlotView[] = [];
    for (let slot = 1; slot <= Math.max(1, Math.min(5, slotCount)); slot += 1) {
      const raw = await this.readSlot(slot);
      const meta = raw === null ? null : readSaveMeta(raw);
      views.push({ slot, raw, meta, corrupt: raw !== null && meta === null });
    }
    return views;
  }

  /**
   * Loads a slot through the Rust importer. Corrupt slots fall back to their
   * previous copy, the autosave checkpoint, then other healthy slots.
   */
  async loadWithRecovery(
    slot: number,
    slotCount: number,
    importFn: (raw: string) => number,
  ): Promise<SaveLoadResult> {
    const tryImport = (raw: string): number => {
      try {
        return importFn(raw);
      } catch {
        return 0;
      }
    };
    const primary = await this.readSlot(slot);
    if (primary === null) {
      return { ok: false, source: 'empty', migrated: false, slot };
    }
    const primaryCode = tryImport(primary);
    if (primaryCode !== 0) {
      return { ok: true, source: 'slot', migrated: primaryCode === 2, slot };
    }
    const backup = await this.readBackup(slot);
    if (backup !== null) {
      const code = tryImport(backup);
      if (code !== 0) {
        await this.backend.write(this.slotKey(slot), backup);
        return { ok: true, source: 'backup', migrated: code === 2, slot };
      }
    }
    const autosave = await this.readAutosave();
    if (autosave !== null) {
      const code = tryImport(autosave);
      if (code !== 0) {
        return { ok: true, source: 'autosave', migrated: code === 2, slot };
      }
    }
    for (let other = 1; other <= Math.min(5, slotCount); other += 1) {
      if (other === slot) continue;
      const raw = await this.readSlot(other);
      if (raw === null) continue;
      const code = tryImport(raw);
      if (code !== 0) {
        return { ok: true, source: 'other', migrated: code === 2, slot: other };
      }
    }
    return { ok: false, source: 'corrupt', migrated: false, slot };
  }
}
