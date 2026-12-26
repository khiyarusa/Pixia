// Stage 10 persistence glue: calls the Rust store (pixia_store.wasm) for all
// migration/validation/serialization/zip/thumbnail work; localStorage is only
// the byte transport in the browser preview (atomic per key). No IR model or
// persistence algorithm lives in TypeScript.
import storeWasmUrl from './wasm/pixia_store.wasm?url';
import type { ProjectDto } from './bridge';

const RECENT_INDEX_KEY = 'pixia.recent.v1';
const PROJECT_KEY_PREFIX = 'pixia.project.v1.';
const AUTOSAVE_KEY = 'pixia.autosave.v1';
const IMPORTED_ASSET_PREFIX = 'pixia.asset.v1.';

const assetModules = import.meta.glob('../../assets-cc0/**/*.{png,wav}', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

export interface RecentProject {
  id: string;
  name: string;
  savedAt: number;
  thumbnail: string;
}

export interface ProjectDiffDto {
  scenes: number;
  entities: number;
  behaviours: number;
  variables: number;
  assets: number;
  summaryFa: string;
  summaryEn: string;
}

export interface ParsedProject {
  project: ProjectDto;
  warnings: string[];
  migrated: boolean;
  fromSchema: number;
}

export interface ImportedProjectZip {
  project: ProjectDto;
  assets: Record<string, string>;
  historyJson: string | null;
  warnings: string[];
  fromSchema: number;
}

export interface RecoveryOffer {
  autosaveFile: string;
  savedAt: number;
  diff: ProjectDiffDto | null;
  hasSavedVersion: boolean;
}

interface StoreWasm {
  memory: WebAssembly.Memory;
  pixia_store_alloc: (len: number) => number;
  pixia_store_free: (ptr: number, len: number) => void;
  pixia_store_migrate: (ptr: number, len: number) => number;
  pixia_store_serialize: (ptr: number, len: number) => number;
  pixia_store_export_zip: (ptr: number, len: number) => number;
  pixia_store_import_zip: (ptr: number, len: number) => number;
  pixia_store_thumbnail: (ptr: number, len: number) => number;
  pixia_store_diff: (ptr: number, len: number) => number;
  pixia_store_import_image: (ptr: number, len: number) => number;
}

interface StoreResponseDto {
  ok: boolean;
  projectJson?: string;
  projectFile?: string;
  historyJson?: string;
  zipBase64?: string;
  files?: string[];
  assets?: Record<string, string>;
  warnings?: string[];
  fromSchema?: number;
  migrated?: boolean;
  totalBytes?: number;
  pngBase64?: string;
  diff?: ProjectDiffDto;
  error?: string;
  sha256?: string;
  width?: number;
  height?: number;
  resized?: boolean;
  frames?: ImportFrameDto[];
  animations?: ImportAnimationDto[];
  oversized?: { width: number; height: number };
}

export interface ImportFrameDto {
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  offsetX: number;
  offsetY: number;
  sourceWidth: number;
  sourceHeight: number;
  durationMs: number;
  pngBase64: string;
  sha256: string;
}

export interface ImportAnimationDto {
  name: string;
  frames: number[];
}

export interface ImageImportOptions {
  mode: 'none' | 'grid' | 'auto';
  rows: number;
  cols: number;
  trim: boolean;
  sheetJson?: string;
  resizeTo?: number;
  maxDim?: number;
}

export interface ImportEntry {
  name: string;
  pngBase64: string;
  sha256: string;
  width: number;
  height: number;
  frameName: string;
  frames?: number;
}

export interface ImageImportResult {
  ok: boolean;
  error?: string;
  sha256?: string;
  width?: number;
  height?: number;
  resized?: boolean;
  frames: ImportFrameDto[];
  animations: ImportAnimationDto[];
  warnings: string[];
  oversized?: { width: number; height: number };
}

let storePromise: Promise<StoreWasm> | null = null;

async function loadStore(): Promise<StoreWasm> {
  if (!storePromise) {
    storePromise = (async () => {
      const response = await fetch(storeWasmUrl);
      if (!response.ok) throw new Error(`Store core failed to load (${response.status})`);
      const bytes = await response.arrayBuffer();
      const { instance } = await WebAssembly.instantiate(bytes, {});
      return instance.exports as unknown as StoreWasm;
    })().catch((error: unknown) => {
      storePromise = null;
      throw error;
    });
  }
  return storePromise;
}

async function storeCall(
  fn:
    | 'pixia_store_migrate'
    | 'pixia_store_serialize'
    | 'pixia_store_export_zip'
    | 'pixia_store_import_zip'
    | 'pixia_store_thumbnail'
    | 'pixia_store_diff'
    | 'pixia_store_import_image',
  request: unknown,
  raw = false,
): Promise<StoreResponseDto> {
  const wasm = await loadStore();
  const input = new TextEncoder().encode(raw ? String(request) : JSON.stringify(request));
  const inPtr = wasm.pixia_store_alloc(input.length);
  new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
  const outPtr = wasm[fn](inPtr, input.length);
  const view = new DataView(wasm.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, outPtr + 4, length));
  wasm.pixia_store_free(outPtr, 4 + length);
  return JSON.parse(text) as StoreResponseDto;
}

function requireOk(response: StoreResponseDto, action: string): StoreResponseDto {
  if (!response.ok) throw new Error(response.error ?? `${action} failed`);
  return response;
}

function storageAvailable(): boolean {
  return typeof window !== 'undefined' && typeof window.localStorage !== 'undefined';
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = '';
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

async function fetchBase64(url: string): Promise<string> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Could not read asset (${response.status})`);
  return bytesToBase64(new Uint8Array(await response.arrayBuffer()));
}

function assetModuleUrl(assetPath: string): string | undefined {
  const suffix = `/${assetPath}`;
  for (const [key, url] of Object.entries(assetModules)) {
    if (key.endsWith(suffix)) return url;
  }
  return undefined;
}

// ---- Imported user assets (byte transport only; Rust owns processing) ----

export async function importImageBytes(
  base64: string,
  fileName: string,
  options: ImageImportOptions,
): Promise<ImageImportResult> {
  const response = await storeCall('pixia_store_import_image', {
    imageBase64: base64,
    fileName,
    mode: options.mode,
    rows: options.rows,
    cols: options.cols,
    trim: options.trim,
    maxDim: options.maxDim ?? 4096,
    resizeTo: options.resizeTo,
    sheetJson: options.sheetJson,
  });
  return {
    ok: response.ok,
    error: response.error,
    sha256: response.sha256,
    width: response.width,
    height: response.height,
    resized: response.resized ?? false,
    frames: response.frames ?? [],
    animations: response.animations ?? [],
    warnings: response.warnings ?? [],
    oversized: response.oversized,
  };
}

export function saveImportedAsset(path: string, pngBase64: string): void {
  if (!storageAvailable()) return;
  try {
    window.localStorage.setItem(`${IMPORTED_ASSET_PREFIX}${path}`, pngBase64);
  } catch {
    // Storage full: the asset stays usable in this session via the memory cache.
  }
}

export function getImportedAssetBase64(path: string): string | undefined {
  if (!storageAvailable()) return undefined;
  const value = window.localStorage.getItem(`${IMPORTED_ASSET_PREFIX}${path}`);
  return value ?? undefined;
}

export function listImportedAssetDataUrls(): Record<string, string> {
  const out: Record<string, string> = {};
  if (!storageAvailable()) return out;
  for (let i = 0; i < window.localStorage.length; i += 1) {
    const key = window.localStorage.key(i) ?? '';
    if (!key.startsWith(IMPORTED_ASSET_PREFIX)) continue;
    const path = key.slice(IMPORTED_ASSET_PREFIX.length);
    const base64 = window.localStorage.getItem(key);
    if (path && base64) out[path] = `data:image/png;base64,${base64}`;
  }
  return out;
}

// ---- Raw project parse/serialize (Rust owned) ----

export async function parseProjectText(raw: string): Promise<ParsedProject> {
  const response = requireOk(await storeCall('pixia_store_migrate', raw, true), 'open project');
  if (!response.projectJson) throw new Error('store returned no project');
  return {
    project: JSON.parse(response.projectJson) as ProjectDto,
    warnings: response.warnings ?? [],
    migrated: response.migrated ?? false,
    fromSchema: response.fromSchema ?? 1,
  };
}

export async function serializeProjectText(
  project: ProjectDto,
  historyJson?: string,
): Promise<string> {
  const response = requireOk(
    await storeCall('pixia_store_serialize', { project, historyJson }),
    'save project',
  );
  if (!response.projectFile) throw new Error('store returned no project file');
  return response.projectFile;
}

export async function diffProjectTexts(before: string, after: string): Promise<ProjectDiffDto> {
  const response = requireOk(
    await storeCall('pixia_store_diff', { beforeProjectJson: before, afterProjectJson: after }),
    'diff projects',
  );
  if (!response.diff) throw new Error('store returned no diff');
  return response.diff;
}

export async function resizeThumbnail(dataUrl: string): Promise<string> {
  const marker = 'base64,';
  const index = dataUrl.indexOf(marker);
  if (index < 0) return '';
  try {
    const response = await storeCall('pixia_store_thumbnail', {
      pngBase64: dataUrl.slice(index + marker.length),
      maxWidth: 320,
      maxHeight: 180,
    });
    if (!response.ok || !response.pngBase64) return '';
    return `data:image/png;base64,${response.pngBase64}`;
  } catch {
    return '';
  }
}

// ---- Recent projects (localStorage byte store) ----

export function listRecentProjects(): RecentProject[] {
  if (!storageAvailable()) return [];
  try {
    const parsed: unknown = JSON.parse(window.localStorage.getItem(RECENT_INDEX_KEY) ?? '[]');
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is RecentProject =>
        typeof item === 'object' &&
        item !== null &&
        typeof (item as RecentProject).id === 'string' &&
        typeof (item as RecentProject).name === 'string' &&
        typeof (item as RecentProject).savedAt === 'number',
    );
  } catch {
    return [];
  }
}

function writeRecentIndex(items: RecentProject[]): void {
  if (!storageAvailable()) return;
  window.localStorage.setItem(RECENT_INDEX_KEY, JSON.stringify(items.slice(0, 12)));
}

export async function saveRecentProject(
  id: string,
  name: string,
  project: ProjectDto,
  historyJson?: string,
  screenshotDataUrl?: string,
): Promise<RecentProject> {
  const file = await serializeProjectText(project, historyJson);
  const thumbnail = screenshotDataUrl ? await resizeThumbnail(screenshotDataUrl) : '';
  const savedAt = Date.now();
  if (storageAvailable()) {
    const payload = JSON.stringify({ name, savedAt, file, historyJson: historyJson ?? null });
    window.localStorage.setItem(`${PROJECT_KEY_PREFIX}${id}`, payload);
    const index = listRecentProjects().filter((item) => item.id !== id);
    index.unshift({ id, name, savedAt, thumbnail });
    writeRecentIndex(index);
    // Explicit save supersedes any older autosave.
    window.localStorage.removeItem(AUTOSAVE_KEY);
  }
  return { id, name, savedAt, thumbnail };
}

export async function openRecentProject(
  id: string,
): Promise<ParsedProject & { name: string; savedAt: number }> {
  if (!storageAvailable()) throw new Error('storage unavailable');
  const raw = window.localStorage.getItem(`${PROJECT_KEY_PREFIX}${id}`);
  if (!raw) throw new Error('saved project was not found');
  let file = '';
  try {
    const parsed = JSON.parse(raw) as { file?: unknown };
    if (typeof parsed.file === 'string') file = parsed.file;
  } catch {
    throw new Error('saved project file is not readable');
  }
  if (!file) throw new Error('saved project file is empty');
  const parsed = await parseProjectText(file);
  const entry = listRecentProjects().find((item) => item.id === id);
  return {
    ...parsed,
    name: entry?.name ?? parsed.project.name,
    savedAt: entry?.savedAt ?? 0,
  };
}

export function renameRecentProject(id: string, name: string): void {
  const trimmed = name.trim();
  if (!trimmed) return;
  const items = listRecentProjects().map((item) =>
    item.id === id ? { ...item, name: trimmed } : item,
  );
  writeRecentIndex(items);
  if (storageAvailable()) {
    const key = `${PROJECT_KEY_PREFIX}${id}`;
    const raw = window.localStorage.getItem(key);
    if (raw) {
      try {
        const parsed = JSON.parse(raw) as Record<string, unknown>;
        parsed.name = trimmed;
        window.localStorage.setItem(key, JSON.stringify(parsed));
      } catch {
        // Keep the recent label; the project file itself is untouched.
      }
    }
  }
}

export function duplicateRecentProject(id: string): RecentProject | null {
  if (!storageAvailable()) return null;
  const items = listRecentProjects();
  const source = items.find((item) => item.id === id);
  if (!source) return null;
  const raw = window.localStorage.getItem(`${PROJECT_KEY_PREFIX}${id}`);
  if (!raw) return null;
  const newId = `p-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
  window.localStorage.setItem(`${PROJECT_KEY_PREFIX}${newId}`, raw);
  const copy: RecentProject = {
    id: newId,
    name: `${source.name} — کپی`,
    savedAt: Date.now(),
    thumbnail: source.thumbnail,
  };
  writeRecentIndex([copy, ...items]);
  return copy;
}

export function deleteRecentProject(id: string): void {
  if (!storageAvailable()) return;
  window.localStorage.removeItem(`${PROJECT_KEY_PREFIX}${id}`);
  writeRecentIndex(listRecentProjects().filter((item) => item.id !== id));
}

// ---- Autosave + crash recovery ----

export async function writeAutosave(project: ProjectDto, projectId?: string): Promise<number> {
  if (!storageAvailable()) return 0;
  const projectFile = await serializeProjectText(project);
  const savedAt = Date.now();
  window.localStorage.setItem(
    AUTOSAVE_KEY,
    JSON.stringify({ projectFile, savedAt, projectId: projectId ?? null }),
  );
  return savedAt;
}

export async function getRecoveryOffer(): Promise<RecoveryOffer | null> {
  if (!storageAvailable()) return null;
  let autosaveFile = '';
  let savedAt = 0;
  let autosaveProjectId: string | null = null;
  try {
    const raw = window.localStorage.getItem(AUTOSAVE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as {
      projectFile?: unknown;
      savedAt?: unknown;
      projectId?: unknown;
    };
    if (typeof parsed.projectFile !== 'string' || typeof parsed.savedAt !== 'number') return null;
    autosaveFile = parsed.projectFile;
    savedAt = parsed.savedAt;
    if (typeof parsed.projectId === 'string') autosaveProjectId = parsed.projectId;
  } catch {
    return null;
  }
  // Validate autosave before offering it.
  try {
    await parseProjectText(autosaveFile);
  } catch {
    return null;
  }
  const recents = listRecentProjects();
  const recent =
    (autosaveProjectId ? recents.find((item) => item.id === autosaveProjectId) : undefined) ??
    recents[0];
  if (!recent) {
    return { autosaveFile, savedAt, diff: null, hasSavedVersion: false };
  }
  if (recent.savedAt >= savedAt) return null;
  const raw = window.localStorage.getItem(`${PROJECT_KEY_PREFIX}${recent.id}`);
  let savedFile = '';
  if (raw) {
    try {
      const parsed = JSON.parse(raw) as { file?: unknown };
      if (typeof parsed.file === 'string') savedFile = parsed.file;
    } catch {
      savedFile = '';
    }
  }
  let diff: ProjectDiffDto | null = null;
  if (savedFile) {
    try {
      diff = await diffProjectTexts(savedFile, autosaveFile);
    } catch {
      diff = null;
    }
  }
  return { autosaveFile, savedAt, diff, hasSavedVersion: true };
}

export function discardAutosave(): void {
  if (storageAvailable()) window.localStorage.removeItem(AUTOSAVE_KEY);
}

export async function readAutosaveProject(): Promise<ParsedProject | null> {
  if (!storageAvailable()) return null;
  try {
    const raw = window.localStorage.getItem(AUTOSAVE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as { projectFile?: unknown };
    if (typeof parsed.projectFile !== 'string') return null;
    return await parseProjectText(parsed.projectFile);
  } catch {
    return null;
  }
}

// ---- Project zip export / import ----

export async function collectProjectAssets(project: ProjectDto): Promise<Record<string, string>> {
  const files: Record<string, string> = {};
  for (const asset of project.assets) {
    if (!/\.(png|wav|jpg|jpeg|webp|ogg|mp3)$/i.test(asset.path)) continue;
    const imported = getImportedAssetBase64(asset.path);
    if (imported) {
      files[asset.path] = imported;
      continue;
    }
    const url = assetModuleUrl(asset.path);
    if (!url) continue;
    files[asset.path] = await fetchBase64(url);
  }
  return files;
}

export async function exportProjectZip(
  project: ProjectDto,
  historyJson?: string,
): Promise<{ zipBase64: string; files: string[]; totalBytes: number }> {
  const assets = await collectProjectAssets(project);
  const response = requireOk(
    await storeCall('pixia_store_export_zip', { project, historyJson, assets }),
    'export project zip',
  );
  if (!response.zipBase64) throw new Error('store returned no zip');
  return {
    zipBase64: response.zipBase64,
    files: response.files ?? [],
    totalBytes: response.totalBytes ?? 0,
  };
}

export function downloadProjectZip(zipBase64: string, projectName: string): void {
  const binary = atob(zipBase64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  const blob = new Blob([bytes], { type: 'application/zip' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  const slug = projectName.trim().replace(/[^a-zA-Z0-9\u0600-\u06FF]+/g, '-') || 'pixia-project';
  anchor.href = url;
  anchor.download = `${slug}.pixia.zip`;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 5000);
}

export async function importProjectZipFile(file: File): Promise<ImportedProjectZip> {
  if (file.size > 64 * 1024 * 1024) {
    throw new Error('zip file is larger than 64 MB');
  }
  const bytes = new Uint8Array(await file.arrayBuffer());
  const response = requireOk(
    await storeCall('pixia_store_import_zip', { zipBase64: bytesToBase64(bytes) }),
    'import project zip',
  );
  if (!response.projectJson) throw new Error('zip contained no project');
  return {
    project: JSON.parse(response.projectJson) as ProjectDto,
    assets: response.assets ?? {},
    historyJson: response.historyJson ?? null,
    warnings: response.warnings ?? [],
    fromSchema: response.fromSchema ?? 1,
  };
}
