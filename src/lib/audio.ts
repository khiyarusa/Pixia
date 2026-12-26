// Original Pixia CC0 sample SFX + looping music (stage 07, docs/06/16).
const modules = import.meta.glob('../../assets-cc0/pixia-original/audio/*.wav', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

const BY_NAME: Record<string, string> = {};
for (const [key, url] of Object.entries(modules)) {
  const file = key.split('/').pop() ?? '';
  BY_NAME[file.replace(/\.wav$/i, '')] = url;
}

export function soundUrl(clip: string): string | undefined {
  return BY_NAME[clip];
}

export function musicUrl(): string | undefined {
  return BY_NAME.music;
}
