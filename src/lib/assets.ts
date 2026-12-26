import { listImportedAssetDataUrls } from './storage';

// Resolves project asset paths (records from Rust IR) to bundled CC0 image URLs
// and content-addressed user-imported assets kept in browser storage.
const modules = import.meta.glob('../../assets-cc0/**/*.png', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

const BY_PATH: Record<string, string> = {};
for (const [key, url] of Object.entries(modules)) {
  const index = key.indexOf('assets-cc0/');
  if (index >= 0) {
    BY_PATH[key.slice(index)] = url;
  }
}

let importedLoaded = false;

export function refreshImportedAssets(): void {
  const imported = listImportedAssetDataUrls();
  for (const [path, url] of Object.entries(imported)) BY_PATH[path] = url;
  importedLoaded = true;
}

export function registerImportedAsset(path: string, pngBase64: string): void {
  const url = `data:image/png;base64,${pngBase64}`;
  BY_PATH[path] = url;
  importedLoaded = true;
}

export function assetUrl(path: string): string | undefined {
  if (!importedLoaded) refreshImportedAssets();
  return BY_PATH[path];
}

export async function loadAssetImages(
  paths: string[],
): Promise<Map<string, HTMLImageElement>> {
  if (!importedLoaded) refreshImportedAssets();
  const result = new Map<string, HTMLImageElement>();
  const unique = [...new Set(paths)];
  await Promise.all(
    unique.map(
      (path) =>
        new Promise<void>((resolve) => {
          const url = BY_PATH[path];
          if (!url) {
            resolve();
            return;
          }
          const image = new Image();
          image.onload = () => {
            result.set(url, image);
            resolve();
          };
          image.onerror = () => resolve();
          image.src = url;
        }),
    ),
  );
  return result;
}

/** Seeds the browser image cache for every asset referenced by the project. */
export function preloadAssetImages(paths: string[]): void {
  for (const path of paths) {
    const url = BY_PATH[path];
    if (!url) continue;
    const image = new Image();
    image.src = url;
  }
}
