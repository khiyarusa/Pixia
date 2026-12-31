#!/usr/bin/env node
// Builds the standalone offline HTML5 bundle of the Pixia editor/runtime.
// Output: release-out/pixia-1.0.0-html5.zip + extracted folder for CI smoke.
// The editor is bundled into ONE self-contained index.html (classic script +
// inlined CSS/fonts/WASM/assets) so it opens from file:// with no server and
// no network. All truth still comes from the Rust/WASM cores built by Vite.
import { build } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import {
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
  existsSync,
  copyFileSync,
} from 'node:fs';
import { join, extname, relative } from 'node:path';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';

const root = process.cwd();
const version = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version;
const workDir = join(root, 'release-out', 'html5-build');
const outDir = join(root, 'release-out', 'dist-html5');
const bundleName = `pixia-${version}-html5`;
const bundleDir = join(root, 'release-out', bundleName);
const zipPath = join(root, 'release-out', `${bundleName}.zip`);

rmSync(workDir, { recursive: true, force: true });
rmSync(outDir, { recursive: true, force: true });
rmSync(bundleDir, { recursive: true, force: true });
mkdirSync(join(root, 'release-out'), { recursive: true });

await build({
  configFile: false,
  root,
  base: './',
  plugins: [svelte()],
  logLevel: 'warn',
  build: {
    target: 'es2022',
    outDir,
    emptyOutDir: true,
    sourcemap: false,
    cssCodeSplit: false,
    modulePreload: false,
    assetsInlineLimit: 100_000_000,
    rollupOptions: {
      output: {
        format: 'iife',
        inlineDynamicImports: true,
        entryFileNames: 'assets/app.js',
        chunkFileNames: 'assets/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
      },
    },
  },
});

const mime = (file) => {
  const ext = extname(file).toLowerCase();
  if (file.endsWith('.wasm.gz') || ext === '.gz') return 'application/gzip';
  switch (ext) {
    case '.wasm': return 'application/wasm';
    case '.png': return 'image/png';
    case '.jpg':
    case '.jpeg': return 'image/jpeg';
    case '.webp': return 'image/webp';
    case '.webm': return 'video/webm';
    case '.mp4': return 'video/mp4';
    case '.wav': return 'audio/wav';
    case '.mp3': return 'audio/mpeg';
    case '.woff2': return 'font/woff2';
    case '.woff': return 'font/woff';
    case '.json': return 'application/json';
    case '.svg': return 'image/svg+xml';
    case '.css': return 'text/css';
    case '.js': return 'text/javascript';
    case '.txt': return 'text/plain; charset=utf-8';
    default: return 'application/octet-stream';
  }
};

const assetsDir = join(outDir, 'assets');
const assetFiles = existsSync(assetsDir)
  ? readdirSync(assetsDir).filter((name) => statSync(join(assetsDir, name)).isFile())
  : [];
const dataUri = (file) =>
  `data:${mime(file)};base64,${readFileSync(file).toString('base64')}`;

const htmlPath = join(outDir, 'index.html');
let html = readFileSync(htmlPath, 'utf8');
let jsName = '';
let cssName = '';
const scriptTag = html.match(
  /<script[^>]*type="module"[^>]*src="(?:\.\/)?assets\/([^"]+)"[^>]*><\/script>/,
);
if (scriptTag) jsName = scriptTag[1];
const linkTag = html.match(
  /<link[^>]*rel="stylesheet"[^>]*href="(?:\.\/)?assets\/([^"]+)"[^>]*>/,
);
if (linkTag) cssName = linkTag[1];
if (!jsName) {
  console.error('Could not find emitted app script in index.html');
  process.exit(1);
}
if (!cssName) {
  console.error('Could not find emitted stylesheet in index.html');
  process.exit(1);
}

let js = readFileSync(join(assetsDir, jsName), 'utf8');
let css = readFileSync(join(assetsDir, cssName), 'utf8');

// Inline every emitted asset referenced by the script/styles (WASM gz, media,
// images, audio). Longest names first so prefixes do not collide.
const ordered = [...assetFiles]
  .filter((name) => name !== jsName && name !== cssName)
  .sort((a, b) => b.length - a.length);
for (const name of ordered) {
  const uri = dataUri(join(assetsDir, name));
  for (const prefix of [`./assets/${name}`, `/assets/${name}`, `assets/${name}`]) {
    js = js.split(prefix).join(uri);
    css = css.split(prefix).join(uri);
  }
}

// Fonts from public/fonts: inline into CSS and expose to the export packager.
const embeddedFonts = {};
const fontDir = join(root, 'public', 'fonts');
for (const name of readdirSync(fontDir)) {
  const file = join(fontDir, name);
  if (!statSync(file).isFile()) continue;
  const base64 = readFileSync(file).toString('base64');
  const uri = `data:${mime(file)};base64,${base64}`;
  for (const prefix of [`../fonts/${name}`, `/fonts/${name}`, `./fonts/${name}`, `fonts/${name}`]) {
    css = css.split(prefix).join(uri);
  }
  if (/\.(woff2|woff|txt)$/i.test(name)) embeddedFonts[name] = base64;
}

if (js.includes('</script')) js = js.split('</script').join('<\\/script');
if (css.includes('</style')) css = css.split('</style').join('<\\/style');

// Replace module tags with classic inline script/style (file:// safe).
html = html
  .replace(/<script[^>]*type="module"[^>]*><\/script>/g, '')
  .replace(/<link[^>]*rel="modulepreload"[^>]*>/g, '')
  .replace(/<link[^>]*rel="stylesheet"[^>]*>/g, '')
  .replace('</head>', () => `<style>${css}</style>\n</head>`)
  .replace(
    '</body>',
    () =>
      `<script>window.__PIXIA_EMBEDDED_FONTS__=${JSON.stringify(embeddedFonts)};</script>\n<script>\n${js}\n</script>\n</body>`,
  );

mkdirSync(bundleDir, { recursive: true });
writeFileSync(join(bundleDir, 'index.html'), html);
writeFileSync(join(bundleDir, 'README.txt'), `Pixia ${version} — standalone offline HTML5 editor bundle

فارسی:
- فایل index.html را در مرورگر باز کنید (دو کلیک، بدون اینترنت و بدون سرور).
- ویرایشگر، پنج قالب کامل، اجرای بازی و خروجی HTML5 همه آفلاین کار می‌کنند.
- ساختهٔ امین — لایسنس کد MIT، دارایی‌ها CC0، فونت‌ها OFL.

English:
- Open index.html in a browser (double-click; works offline, no server).
- The editor, all five templates, Play mode and HTML5 export work offline.
- Made by Amin — code MIT, bundled assets CC0, fonts OFL.
`);
mkdirSync(join(bundleDir, 'licences'), { recursive: true });
for (const name of ['OFL-Vazirmatn.txt', 'OFL-Inter.txt']) {
  copyFileSync(join(root, 'public', 'fonts', name), join(bundleDir, 'licences', name));
}
if (existsSync(join(root, 'assets-cc0', 'SOURCE.md'))) {
  copyFileSync(join(root, 'assets-cc0', 'SOURCE.md'), join(bundleDir, 'licences', 'CC0-SOURCE.md'));
}

// Deterministic zip: fixed mtimes, sorted entry order.
const fixed = new Date('2026-01-01T00:00:00Z');
const resetTimes = (dir) => {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) resetTimes(p);
    else utimesSync(p, fixed, fixed);
  }
};
resetTimes(bundleDir);
const entries = [];
const collect = (dir) => {
  for (const name of readdirSync(dir).sort()) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) collect(p);
    else entries.push(relative(bundleDir, p));
  }
};
collect(bundleDir);
execFileSync('zip', ['-X', '-9', '-q', zipPath, ...entries], { cwd: bundleDir });

const size = statSync(zipPath).size;
const htmlSize = statSync(join(bundleDir, 'index.html')).size;
const hash = createHash('sha256').update(readFileSync(zipPath)).digest('hex');
const meta = {
  file: `${bundleName}.zip`,
  bytes: size,
  sha256: hash,
  entry: 'index.html',
  indexBytes: htmlSize,
  externals: 0,
};
writeFileSync(join(root, 'release-out', 'html5-meta.json'), JSON.stringify(meta, null, 2) + '\n');
console.log(
  `HTML5 offline bundle: ${bundleName}.zip ${(size / 1024 / 1024).toFixed(2)} MB, index.html ${(htmlSize / 1024 / 1024).toFixed(2)} MB, sha256 ${hash}`,
);
