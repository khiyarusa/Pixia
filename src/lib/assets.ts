// Resolves project asset paths (records from Rust IR) to bundled CC0 image URLs.
const modules = import.meta.glob('../../assets-cc0/kenney-match3/sprites/**/*.png', {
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

export function assetUrl(path: string): string | undefined {
  return BY_PATH[path];
}

export async function loadAssetImages(
  paths: string[],
): Promise<Map<string, HTMLImageElement>> {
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
