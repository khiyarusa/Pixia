// HTML5 export bridge: gathers project assets/fonts/shell, calls the Rust
// packager (pixia_export.wasm), and offers zip download + run-now preview.
// Rust owns validation, atlas packing, stripping, credits and deterministic zip.
import exportWasmUrl from './wasm/pixia_export.wasm.gz?url';
import runtimeWasmUrl from './wasm/pixia_runtime.wasm.gz?url';
import gameJsRaw from './export-game.js?raw';
import gameCssSource from './export-game.css?raw';
import { WORKER_SOURCE } from './scriptRuntime';

const gameJsSource = gameJsRaw.replace(
  "/*__PIXIA_SCRIPT_WORKER__*/ ''",
  JSON.stringify(WORKER_SOURCE),
);
import type { ProjectDto } from './bridge';
import { getImportedAssetBase64 } from './storage';
import { fetchGzipBytes } from './wasmLoad';

const assetModules = import.meta.glob('../../assets-cc0/**/*.{png,wav}', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

const FONT_FILES = [
  'Vazirmatn-Variable.woff2',
  'Inter-Variable.woff2',
  'OFL-Vazirmatn.txt',
  'OFL-Inter.txt',
] as const;

export interface ExportedFileInfo {
  path: string;
  size: number;
  hash: string;
}

export interface AudioTierEstimateDto {
  highBytes: number;
  mediumBytes: number;
  lowBytes: number;
  noteFa: string;
  noteEn: string;
}
export interface OptimizerSuggestionDto {
  id: string;
  titleFa: string;
  titleEn: string;
  detailFa: string;
  detailEn: string;
  fix?: string;
}
export interface OptimizerReportDto {
  atlasWidth: number;
  atlasHeight: number;
  atlasFormat: string;
  atlasBytes: number;
  atlasEfficiencyPct: number;
  trimmed: boolean;
  sourcePngBytes: number;
  audioBytes: number;
  audioTiers: AudioTierEstimateDto;
  suggestions: OptimizerSuggestionDto[];
}

export interface ExportReport {
  title: string;
  engine: string;
  schemaVersion: number;
  sceneCount: number;
  files: ExportedFileInfo[];
  totalBytes: number;
  zipBytes: number;
  zipHash: string;
  categories: Record<string, number>;
  stripped: string[];
  warnings: string[];
  singleFileBytes?: number;
  singleFileOverLimit?: boolean;
  optimizer?: OptimizerReportDto;
}

export interface DesktopSettings {
  width: number;
  height: number;
  fullscreen: boolean;
}

export interface AndroidInfo {
  unsigned: boolean;
  apkBuilt: boolean;
  coreFilesMatch: boolean;
  coreHash: string;
  orientation: string;
  safeAreaInset: number;
  defaultLowTier: boolean;
  touchControls: number;
  wrapperFiles: number;
  icon: string;
  signingNoteFa: string;
  signingNoteEn: string;
}

export interface DesktopInfo {
  unsigned: boolean;
  coreFilesMatch: boolean;
  coreHash: string;
  width: number;
  height: number;
  fullscreen: boolean;
  wrapperFiles: number;
  icon: string;
}

export interface ExportResult {
  zipBytes: Uint8Array;
  runHtml: string;
  report: ExportReport;
  fileName: string;
  target: 'web' | 'desktop' | 'android';
  desktopInfo?: DesktopInfo;
  androidInfo?: AndroidInfo;
}

interface ExportResponseDto {
  ok: boolean;
  zipBase64?: string;
  runHtml?: string;
  report?: ExportReport;
  desktopInfo?: DesktopInfo;
  androidInfo?: AndroidInfo;
  error?: { code: string; message: string };
}

interface ExportWasmExports {
  memory: WebAssembly.Memory;
  pixia_alloc: (len: number) => number;
  pixia_free: (ptr: number, len: number) => void;
  pixia_export_call: (ptr: number, len: number) => number;
}

let exportWasmPromise: Promise<ExportWasmExports> | null = null;

async function loadExportWasm(): Promise<ExportWasmExports> {
  if (!exportWasmPromise) {
    exportWasmPromise = (async () => {
      const bytes = await fetchGzipBytes(exportWasmUrl, 'Export packager');
      const { instance } = await WebAssembly.instantiate(bytes, {});
      return instance.exports as unknown as ExportWasmExports;
    })().catch((error: unknown) => {
      exportWasmPromise = null;
      throw error;
    });
  }
  return exportWasmPromise;
}

function bytesToBase64(bytes: Uint8Array): string {
  let binary = '';
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function base64ToBytes(text: string): Uint8Array {
  const binary = atob(text);
  const out = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) out[i] = binary.charCodeAt(i);
  return out;
}

function assetModuleUrl(assetPath: string): string | undefined {
  const suffix = `/${assetPath}`;
  for (const [key, url] of Object.entries(assetModules)) {
    if (key.endsWith(suffix)) return url;
  }
  return undefined;
}

async function fetchBase64(url: string): Promise<string> {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Could not load export input (${response.status})`);
  return bytesToBase64(new Uint8Array(await response.arrayBuffer()));
}

export function exportFileName(
  projectName: string,
  target: 'web' | 'desktop' | 'android' = 'web',
): string {
  const slug = projectName
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9\u0600-\u06FF]+/g, '-')
    .replace(/^-+|-+$/g, '');
  const suffix = target === 'desktop' ? 'desktop' : target === 'android' ? 'android' : 'html5';
  return `${slug || 'pixia-game'}-${suffix}.zip`;
}

/**
 * Runs the real Rust HTML5 packager for the current project.
 * Progress: 0 = validate/prepare, 1 = pack assets, 2 = wasm emit, 3 = done.
 */
export async function exportHtml5(
  project: ProjectDto,
  onProgress?: (step: number) => void,
  outputName?: string,
  icon?: string,
): Promise<ExportResult> {
  return runExport(project, 'web', undefined, onProgress, outputName, icon);
}

/** Matches the HTML5 core files + unsigned Tauri desktop wrapper (stage 40). */
export async function exportDesktop(
  project: ProjectDto,
  desktop: DesktopSettings,
  onProgress?: (step: number) => void,
  outputName?: string,
  icon?: string,
): Promise<ExportResult> {
  return runExport(project, 'desktop', desktop, onProgress, outputName, icon);
}

/** Same HTML5 core + Tauri mobile wrapper with touch/mobile settings (stage 41). */
export async function exportAndroid(
  project: ProjectDto,
  onProgress?: (step: number) => void,
  outputName?: string,
  icon?: string,
): Promise<ExportResult> {
  return runExport(project, 'android', undefined, onProgress, outputName, icon);
}

async function runExport(
  project: ProjectDto,
  target: 'web' | 'desktop' | 'android',
  desktop: DesktopSettings | undefined,
  onProgress?: (step: number) => void,
  outputName?: string,
  icon?: string,
): Promise<ExportResult> {
  onProgress?.(0);
  const neededPaths = new Set<string>();
  for (const asset of project.assets) {
    if (/\.(png|wav)$/i.test(asset.path)) neededPaths.add(asset.path);
  }
  const assetFiles: Record<string, string> = {};
  for (const path of neededPaths) {
    const imported = getImportedAssetBase64(path);
    if (imported) {
      assetFiles[path] = imported;
      continue;
    }
    const url = assetModuleUrl(path);
    if (!url) throw new Error(`Asset is not bundled: ${path}`);
    assetFiles[path] = await fetchBase64(url);
  }
  const fonts: Record<string, string> = {};
  const embeddedFonts =
    typeof window !== 'undefined'
      ? (window as unknown as { __PIXIA_EMBEDDED_FONTS__?: Record<string, string> })
          .__PIXIA_EMBEDDED_FONTS__
      : undefined;
  for (const name of FONT_FILES) {
    if (embeddedFonts?.[name]) {
      fonts[name] = embeddedFonts[name];
      continue;
    }
    const url = new URL(`fonts/${name}`, document.baseURI).href;
    fonts[name] = await fetchBase64(url);
  }
  const runtimeWasm = bytesToBase64(new Uint8Array(await fetchGzipBytes(runtimeWasmUrl, 'Runtime WASM')));
  onProgress?.(1);
  const wasm = await loadExportWasm();
  const request = {
    project,
    assetFiles,
    runtimeWasm,
    gameJs: gameJsSource,
    fonts,
    gameCss: gameCssSource,
    icon: icon ?? 'logo',
    target: target === 'desktop' ? 'desktop' : target === 'android' ? 'android' : 'html5',
    desktop: target === 'desktop' ? desktop : undefined,
  };
  const encoded = new TextEncoder().encode(JSON.stringify(request));
  const inPtr = wasm.pixia_alloc(encoded.length);
  new Uint8Array(wasm.memory.buffer, inPtr, encoded.length).set(encoded);
  const outPtr = wasm.pixia_export_call(inPtr, encoded.length);
  const view = new DataView(wasm.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const payload = new Uint8Array(wasm.memory.buffer, outPtr + 4, length);
  const text = new TextDecoder().decode(payload);
  wasm.pixia_free(outPtr, 4 + length);
  onProgress?.(2);
  const response = JSON.parse(text) as ExportResponseDto;
  if (!response.ok || !response.zipBase64 || !response.runHtml || !response.report) {
    const message = response.error?.message ?? 'Export failed';
    throw new Error(message);
  }
  const zipBytes = base64ToBytes(response.zipBase64);
  onProgress?.(3);
  const title = outputName?.trim() || project.name;
  return {
    zipBytes,
    runHtml: response.runHtml,
    report: response.report,
    fileName: exportFileName(title, target),
    target,
    desktopInfo: response.desktopInfo,
    androidInfo: response.androidInfo,
  };
}

export function downloadExportZip(result: ExportResult): void {
  const blob = new Blob([result.zipBytes.buffer as ArrayBuffer], { type: 'application/zip' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = result.fileName;
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 5000);
}

export interface ExportModResult {
  zipBytes: Uint8Array;
  modJson: string;
  fileName: string;
}

export async function exportMod(
  project: ProjectDto,
  outputName?: string,
): Promise<ExportModResult> {
  const wasm = await loadExportWasm();
  const request = {
    project,
    assetFiles: {},
    runtimeWasm: '',
    gameJs: '',
    fonts: {},
    icon: 'logo',
    target: 'mod',
  };
  const encoded = new TextEncoder().encode(JSON.stringify(request));
  const inPtr = wasm.pixia_alloc(encoded.length);
  new Uint8Array(wasm.memory.buffer, inPtr, encoded.length).set(encoded);
  const outPtr = wasm.pixia_export_call(inPtr, encoded.length);
  const view = new DataView(wasm.memory.buffer);
  const length = view.getUint32(outPtr, true);
  const payload = new Uint8Array(wasm.memory.buffer, outPtr + 4, length);
  const text = new TextDecoder().decode(payload);
  wasm.pixia_free(outPtr, 4 + length);
  const response = JSON.parse(text) as {
    ok: boolean;
    zipBase64?: string;
    runHtml?: string;
    error?: { message: string };
  };
  if (!response.ok || !response.zipBase64 || response.runHtml === undefined) {
    throw new Error(response.error?.message ?? 'Mod export failed');
  }
  const title = outputName?.trim() || project.name;
  const slug = title.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
  return {
    zipBytes: base64ToBytes(response.zipBase64),
    modJson: response.runHtml,
    fileName: `${slug || 'pixia-mod'}-mod.zip`,
  };
}

export function downloadModZip(result: ExportModResult): void {
  const blob = new Blob([result.zipBytes.buffer as ArrayBuffer], { type: 'application/zip' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = result.fileName;
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 5000);
}

export function downloadSingleHtml(result: ExportResult): void {
  const blob = new Blob([result.runHtml], { type: 'text/html;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = result.fileName.replace(/\.zip$/i, '') + '.html';
  anchor.style.display = 'none';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 5000);
}

export function openExportedGame(result: ExportResult): void {
  const blob = new Blob([result.runHtml], { type: 'text/html;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  window.open(url, '_blank', 'noopener');
}
