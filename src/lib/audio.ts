// Audio asset resolution (stage 16): project audio paths -> bundled CC0 URLs or
// user-imported/localStorage data URLs, keyed by clip name for behaviour cards.
import { getImportedAssetBase64 } from './storage';
import type { AssetDto } from './bridge';

const modules = import.meta.glob('../../assets-cc0/pixia-original/audio/*.wav', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

const BY_PATH: Record<string, string> = {};
const BY_NAME: Record<string, string> = {};
for (const [key, url] of Object.entries(modules)) {
  BY_PATH[key.replace(/^\.\.\/\.\.\//, '')] = url;
  const file = key.split('/').pop() ?? '';
  BY_NAME[file.replace(/\.wav$/i, '').toLowerCase()] = url;
}

const sessionAudio = new Map<string, string>();

export function registerAudioAsset(path: string, wavBase64: string): void {
  sessionAudio.set(path, `data:audio/wav;base64,${wavBase64}`);
}

export function audioUrlForPath(path: string): string | undefined {
  if (BY_PATH[path]) return BY_PATH[path];
  const session = sessionAudio.get(path);
  if (session) return session;
  const stored = getImportedAssetBase64(path);
  if (stored) return `data:audio/wav;base64,${stored}`;
  // Bundled audio assets may live under a different folder but share a filename.
  const file = path.split('/').pop() ?? '';
  const stem = file.replace(/\.wav$/i, '').toLowerCase();
  return BY_NAME[stem];
}

export function audioClipName(path: string): string {
  const file = path.split('/').pop() ?? path;
  const dot = file.lastIndexOf('.');
  return (dot > 0 ? file.slice(0, dot) : file).toLowerCase();
}

export function soundUrl(clip: string): string | undefined {
  return BY_NAME[clip.toLowerCase()];
}

export function musicUrl(): string | undefined {
  return BY_NAME.music;
}

/** Creates a clip -> URL resolver backed by the project's audio assets. */
export function projectClipResolver(assets: readonly AssetDto[]): (clip: string) => string | undefined {
  const map = new Map<string, string>();
  for (const asset of assets) {
    if (asset.kind !== 'sound' && asset.kind !== 'music') continue;
    const url = audioUrlForPath(asset.path);
    if (!url) continue;
    map.set(audioClipName(asset.path), url);
    map.set(asset.name.toLowerCase(), url);
  }
  return (clip: string) => {
    const key = clip.toLowerCase();
    return map.get(key) ?? soundUrl(key);
  };
}
