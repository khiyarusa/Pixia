<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { COPY, type Lang } from './i18n';
  import { importImageBytes, type ImportEntry } from './storage';

  interface Props {
    lang: Lang;
    onClose: () => void;
    onSaved: (entry: ImportEntry) => Promise<void>;
  }

  let { lang, onClose, onSaved }: Props = $props();
  const ui = $derived(COPY[lang].editor.pixelUi);

  const W = 32;
  const H = 32;
  const ZOOMS = [1, 2, 4, 8, 12, 16, 24, 32];
  const TOOLS = ['pencil', 'eraser', 'fill', 'line', 'rect', 'eyedropper'] as const;
  type Tool = (typeof TOOLS)[number];

  const PALETTES: Record<string, { name: string; colors: string[] }> = {
    forest: {
      name: 'جنگل',
      colors: ['#0b132b', '#1c2541', '#3a506b', '#2e8b57', '#5bc0be', '#6fffe9', '#ffd166', '#ef476f', '#f8f9fa'],
    },
    sunset: {
      name: 'غروب',
      colors: ['#2d1b4e', '#7b2cbf', '#c9184a', '#ff6b6b', '#ff9f1c', '#ffd166', '#fff3b0', '#ffffff'],
    },
    ocean: {
      name: 'اقیانوس',
      colors: ['#03045e', '#023e8a', '#0077b6', '#0096c7', '#00b4d8', '#48cae4', '#90e0ef', '#caf0f8', '#ffffff'],
    },
    neon: {
      name: 'نئون',
      colors: ['#0d0221', '#261447', '#ff2a6d', '#d1f7ff', '#05d9e8', '#7700ff', '#f9f871', '#ffffff'],
    },
  };
  const paletteNamesEn: Record<string, string> = {
    forest: 'Forest',
    sunset: 'Sunset',
    ocean: 'Ocean',
    neon: 'Neon',
  };

  let frames = $state.raw<Uint8ClampedArray[]>([
    new Uint8ClampedArray(W * H * 4),
    new Uint8ClampedArray(W * H * 4),
  ]);
  let frameIndex = $state(0);
  let tool = $state<Tool>('pencil');
  let color = $state('#ffd166');
  let zoomIndex = $state(4);
  let mirrorX = $state(false);
  let mirrorY = $state(false);
  let onion = $state(false);
  let showGrid = $state(true);
  let paletteKey = $state('forest');
  let paletteColors = $state<string[]>([...PALETTES.forest?.colors ?? []]);
  let revision = $state(0);
  let undoStack: Uint8ClampedArray[][] = [];
  let redoStack: Uint8ClampedArray[][] = [];
  let playing = $state(false);
  let fps = $state(8);
  let loopMode = $state<'loop' | 'once'>('loop');
  let name = $state('');
  let saving = $state(false);
  let saveError = $state('');
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let thumbEl = $state<HTMLCanvasElement | null>(null);
  let playTimer: ReturnType<typeof setInterval> | undefined;

  let drawing = false;
  let strokeSnapshot: Uint8ClampedArray[] | null = null;
  let previewFrame: Uint8ClampedArray | null = null;
  let lastX = -1;
  let lastY = -1;
  let startX = 0;
  let startY = 0;
  let hoverX = $state(-1);
  let hoverY = $state(-1);

  const pixelSize = $derived(ZOOMS[zoomIndex] ?? 12);
  const zoomPercent = $derived(pixelSize * 100);
  const stats = $derived.by(() => {
    revision;
    const frame = frames[frameIndex] ?? new Uint8ClampedArray(W * H * 4);
    let drawn = 0;
    const colors = new Set<string>();
    for (let i = 0; i < frame.length; i += 4) {
      if ((frame[i + 3] ?? 0) > 0) {
        drawn += 1;
        colors.add(`${frame[i]},${frame[i + 1]},${frame[i + 2]},${frame[i + 3]}`);
      }
    }
    return { drawn, colors: colors.size, undo: undoStack.length, redo: redoStack.length };
  });
  const frameList = $derived.by(() => {
    revision;
    return frames.map((_, index) => index);
  });

  function hexToRgba(hex: string): [number, number, number, number] {
    const clean = hex.replace('#', '');
    return [
      parseInt(clean.slice(0, 2), 16),
      parseInt(clean.slice(2, 4), 16),
      parseInt(clean.slice(4, 6), 16),
      255,
    ];
  }

  function rgbaToHex(r: number, g: number, b: number): string {
    return `#${[r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('')}`;
  }

  function setPixel(frame: Uint8ClampedArray, x: number, y: number, rgba: [number, number, number, number], mirror: boolean): void {
    if (x < 0 || y < 0 || x >= W || y >= H) return;
    const apply = (px: number, py: number) => {
      if (px < 0 || py < 0 || px >= W || py >= H) return;
      const i = (py * W + px) * 4;
      frame[i] = rgba[0];
      frame[i + 1] = rgba[1];
      frame[i + 2] = rgba[2];
      frame[i + 3] = rgba[3];
    };
    apply(x, y);
    if (mirror) {
      if (mirrorX) apply(W - 1 - x, y);
      if (mirrorY) apply(x, H - 1 - y);
      if (mirrorX && mirrorY) apply(W - 1 - x, H - 1 - y);
    }
  }

  function getPixel(frame: Uint8ClampedArray, x: number, y: number): [number, number, number, number] {
    const i = (y * W + x) * 4;
    return [frame[i] ?? 0, frame[i + 1] ?? 0, frame[i + 2] ?? 0, frame[i + 3] ?? 0];
  }

  function linePoints(x0: number, y0: number, x1: number, y1: number): Array<[number, number]> {
    const points: Array<[number, number]> = [];
    let x = x0;
    let y = y0;
    const dx = Math.abs(x1 - x0);
    const dy = Math.abs(y1 - y0);
    const sx = x0 < x1 ? 1 : -1;
    const sy = y0 < y1 ? 1 : -1;
    let err = dx - dy;
    for (let guard = 0; guard < 4096; guard += 1) {
      points.push([x, y]);
      if (x === x1 && y === y1) break;
      const e2 = 2 * err;
      if (e2 > -dy) {
        err -= dy;
        x += sx;
      }
      if (e2 < dx) {
        err += dx;
        y += sy;
      }
    }
    return points;
  }

  function cloneFrames(): Uint8ClampedArray[] {
    return frames.map((frame) => new Uint8ClampedArray(frame));
  }

  function pushUndo(): void {
    undoStack.push(cloneFrames());
    if (undoStack.length > 80) undoStack.shift();
    redoStack = [];
  }

  function undo(): void {
    if (playing || undoStack.length === 0) return;
    const previous = undoStack.pop();
    if (!previous) return;
    redoStack.push(cloneFrames());
    frames = previous;
    frameIndex = Math.min(frameIndex, frames.length - 1);
    revision += 1;
    renderAll();
  }

  function redo(): void {
    if (playing || redoStack.length === 0) return;
    const next = redoStack.pop();
    if (!next) return;
    undoStack.push(cloneFrames());
    frames = next;
    revision += 1;
    renderAll();
  }

  function drawToCanvas(): void {
    if (!canvasEl) return;
    if (canvasEl.width !== W || canvasEl.height !== H) {
      canvasEl.width = W;
      canvasEl.height = H;
    }
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;
    const base = previewFrame ?? frames[frameIndex];
    if (!base) return;
    const image = ctx.createImageData(W, H);
    image.data.set(base);
    if (onion && !playing && frameIndex > 0 && !previewFrame) {
      const prev = frames[frameIndex - 1];
      if (prev) {
        for (let i = 0; i < image.data.length; i += 4) {
          if (image.data[i + 3] === 0 && (prev[i + 3] ?? 0) > 0) {
            image.data[i] = prev[i] ?? 0;
            image.data[i + 1] = prev[i + 1] ?? 0;
            image.data[i + 2] = prev[i + 2] ?? 0;
            image.data[i + 3] = Math.round((prev[i + 3] ?? 0) * 0.35);
          }
        }
      }
    }
    ctx.putImageData(image, 0, 0);
    drawThumb();
  }

  function drawThumb(): void {
    if (!thumbEl) return;
    thumbEl.width = W;
    thumbEl.height = H;
    const ctx = thumbEl.getContext('2d');
    const frame = frames[frameIndex];
    if (!ctx || !frame) return;
    const image = ctx.createImageData(W, H);
    image.data.set(frame);
    ctx.putImageData(image, 0, 0);
  }

  function renderAll(): void {
    drawToCanvas();
  }

  function pixelAt(event: PointerEvent): { x: number; y: number } | null {
    if (!canvasEl) return null;
    const rect = canvasEl.getBoundingClientRect();
    const scaleX = W / rect.width;
    const scaleY = H / rect.height;
    const x = Math.floor((event.clientX - rect.left) * scaleX);
    const y = Math.floor((event.clientY - rect.top) * scaleY);
    if (x < 0 || y < 0 || x >= W || y >= H) return null;
    return { x, y };
  }

  function floodFill(frame: Uint8ClampedArray, sx: number, sy: number, rgba: [number, number, number, number]): void {
    const target = getPixel(frame, sx, sy);
    if (target[0] === rgba[0] && target[1] === rgba[1] && target[2] === rgba[2] && target[3] === rgba[3]) {
      return;
    }
    const stack: Array<[number, number]> = [[sx, sy]];
    const seen = new Set<number>([sy * W + sx]);
    while (stack.length > 0) {
      const [x, y] = stack.pop()!;
      const p = getPixel(frame, x, y);
      if (p[0] !== target[0] || p[1] !== target[1] || p[2] !== target[2] || p[3] !== target[3]) continue;
      const i = (y * W + x) * 4;
      frame[i] = rgba[0];
      frame[i + 1] = rgba[1];
      frame[i + 2] = rgba[2];
      frame[i + 3] = rgba[3];
      for (const [nx, ny] of [
        [x + 1, y],
        [x - 1, y],
        [x, y + 1],
        [x, y - 1],
      ] as Array<[number, number]>) {
        if (nx < 0 || ny < 0 || nx >= W || ny >= H) continue;
        const key = ny * W + nx;
        if (!seen.has(key)) {
          seen.add(key);
          stack.push([nx, ny]);
        }
      }
    }
  }

  function drawShapePreview(x: number, y: number): void {
    if (!strokeSnapshot) return;
    const snapshotFrame = strokeSnapshot[frameIndex];
    if (!snapshotFrame) return;
    const frame = new Uint8ClampedArray(snapshotFrame);
    const rgba = tool === 'eraser' ? ([0, 0, 0, 0] as [number, number, number, number]) : hexToRgba(color);
    if (tool === 'line') {
      for (const [px, py] of linePoints(startX, startY, x, y)) setPixel(frame, px, py, rgba, true);
    } else if (tool === 'rect') {
      const x0 = Math.min(startX, x);
      const x1 = Math.max(startX, x);
      const y0 = Math.min(startY, y);
      const y1 = Math.max(startY, y);
      for (let px = x0; px <= x1; px += 1) {
        setPixel(frame, px, y0, rgba, true);
        setPixel(frame, px, y1, rgba, true);
      }
      for (let py = y0; py <= y1; py += 1) {
        setPixel(frame, x0, py, rgba, true);
        setPixel(frame, x1, py, rgba, true);
      }
    }
    previewFrame = frame;
    drawToCanvas();
  }

  function onPointerDown(event: PointerEvent): void {
    if (playing) return;
    const pos = pixelAt(event);
    if (!pos) return;
    event.preventDefault();
    canvasEl?.setPointerCapture(event.pointerId);
    const { x, y } = pos;
    if (tool === 'eyedropper') {
      const frame = frames[frameIndex];
      if (!frame) return;
      const px = getPixel(frame, x, y);
      if (px[3] > 0) color = rgbaToHex(px[0], px[1], px[2]);
      return;
    }
    if (tool === 'fill') {
      const frame = frames[frameIndex];
      if (!frame) return;
      pushUndo();
      floodFill(frame, x, y, hexToRgba(color));
      revision += 1;
      drawToCanvas();
      return;
    }
    pushUndo();
    strokeSnapshot = cloneFrames();
    drawing = true;
    lastX = x;
    lastY = y;
    startX = x;
    startY = y;
    if (tool === 'line' || tool === 'rect') {
      drawShapePreview(x, y);
    } else {
      const frame = frames[frameIndex];
      if (frame) {
        const rgba = tool === 'eraser' ? ([0, 0, 0, 0] as [number, number, number, number]) : hexToRgba(color);
        setPixel(frame, x, y, rgba, true);
      }
      revision += 1;
      drawToCanvas();
    }
  }

  function onPointerMove(event: PointerEvent): void {
    const pos = pixelAt(event);
    if (!pos) return;
    hoverX = pos.x;
    hoverY = pos.y;
    if (!drawing) return;
    const { x, y } = pos;
    if (tool === 'line' || tool === 'rect') {
      drawShapePreview(x, y);
      return;
    }
    const frame = frames[frameIndex];
    if (!frame) return;
    const rgba = tool === 'eraser' ? ([0, 0, 0, 0] as [number, number, number, number]) : hexToRgba(color);
    for (const [px, py] of linePoints(lastX, lastY, x, y)) setPixel(frame, px, py, rgba, true);
    lastX = x;
    lastY = y;
    revision += 1;
    drawToCanvas();
  }

  function onPointerUp(event: PointerEvent): void {
    if (!drawing) return;
    drawing = false;
    if (tool === 'line' || tool === 'rect') {
      if (previewFrame) {
        const target = frames[frameIndex];
        if (target) target.set(previewFrame);
      }
      previewFrame = null;
    }
    strokeSnapshot = null;
    revision += 1;
    drawToCanvas();
    try {
      canvasEl?.releasePointerCapture(event.pointerId);
    } catch {
      // Pointer was already released.
    }
  }

  function selectTool(next: Tool): void {
    tool = next;
    playing = false;
    stopPlay();
  }

  function selectPalette(key: string): void {
    const palette = PALETTES[key];
    if (!palette) return;
    paletteKey = key;
    paletteColors = palette.colors;
    color = palette.colors[0] ?? '#ffffff';
  }

  function extractPalette(): void {
    const frame = frames[frameIndex];
    if (!frame) return;
    const counts = new Map<string, number>();
    for (let i = 0; i < frame.length; i += 4) {
      if ((frame[i + 3] ?? 0) === 0) continue;
      const hex = rgbaToHex(frame[i] ?? 0, frame[i + 1] ?? 0, frame[i + 2] ?? 0);
      counts.set(hex, (counts.get(hex) ?? 0) + 1);
    }
    const sorted = [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([hex]) => hex);
    if (sorted.length > 0) {
      paletteKey = 'extracted';
      paletteColors = sorted;
      color = sorted[0] ?? color;
    }
  }

  function addFrame(duplicate: boolean): void {
    pushUndo();
    const source = frames[frameIndex];
    const nextFrame = new Uint8ClampedArray(W * H * 4);
    if (duplicate && source) nextFrame.set(source);
    const insertAt = frameIndex + 1;
    const nextList = [...frames];
    nextList.splice(insertAt, 0, nextFrame);
    frames = nextList;
    frameIndex = insertAt;
    revision += 1;
    renderAll();
  }

  function deleteFrame(): void {
    if (frames.length <= 1) return;
    pushUndo();
    const nextList = [...frames];
    nextList.splice(frameIndex, 1);
    frames = nextList;
    frameIndex = Math.max(0, Math.min(frameIndex, frames.length - 1));
    revision += 1;
    renderAll();
  }

  function selectFrame(index: number): void {
    if (index < 0 || index >= frames.length) return;
    frameIndex = index;
    revision += 1;
    renderAll();
  }

  function zoom(delta: number): void {
    zoomIndex = Math.max(0, Math.min(ZOOMS.length - 1, zoomIndex + delta));
  }

  function stopPlay(): void {
    if (playTimer) clearInterval(playTimer);
    playTimer = undefined;
    playing = false;
  }

  function togglePlay(): void {
    if (playing) {
      stopPlay();
      renderAll();
      return;
    }
    if (frames.length <= 1) return;
    playing = true;
    playTimer = setInterval(() => {
      if (!playing) return;
      const next = frameIndex + 1;
      if (next >= frames.length) {
        if (loopMode === 'once') {
          stopPlay();
          frameIndex = frames.length - 1;
          revision += 1;
          renderAll();
          return;
        }
        frameIndex = 0;
      } else {
        frameIndex = next;
      }
      revision += 1;
      drawToCanvas();
    }, Math.max(30, Math.round(1000 / Math.max(1, fps))));
  }

  async function saveSprite(): Promise<void> {
    if (saving) return;
    saving = true;
    saveError = '';
    try {
      const sheet = document.createElement('canvas');
      sheet.width = W * frames.length;
      sheet.height = H;
      const ctx = sheet.getContext('2d');
      if (!ctx) throw new Error('canvas unavailable');
      const sheetImage = ctx.createImageData(W * frames.length, H);
      frames.forEach((frame, index) => {
        for (let y = 0; y < H; y += 1) {
          const src = y * W * 4;
          const dst = (y * W * frames.length + index * W) * 4;
          sheetImage.data.set(frame.subarray(src, src + W * 4), dst);
        }
      });
      ctx.putImageData(sheetImage, 0, 0);
      const dataUrl = sheet.toDataURL('image/png');
      const base64 = dataUrl.slice(dataUrl.indexOf('base64,') + 7);
      const trimmedName = name.trim() || ui.defaultName;
      const result = await importImageBytes(base64, `${trimmedName}.png`, {
        mode: 'none',
        rows: 1,
        cols: 1,
        trim: false,
      });
      if (!result.ok || !result.frames[0]) {
        throw new Error(result.error ?? 'save failed');
      }
      const frame = result.frames[0];
      await onSaved({
        name: trimmedName,
        pngBase64: frame.pngBase64,
        sha256: frame.sha256,
        width: frame.width,
        height: frame.height,
        frameName: frame.name,
        frames: frames.length,
      });
      onClose();
    } catch (error) {
      saveError = error instanceof Error ? error.message : String(error);
    } finally {
      saving = false;
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
      event.preventDefault();
      if (event.shiftKey) redo();
      else undo();
      return;
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'y') {
      event.preventDefault();
      redo();
      return;
    }
    switch (event.key.toLowerCase()) {
      case 'b':
      case 'p':
        selectTool('pencil');
        break;
      case 'e':
        selectTool('eraser');
        break;
      case 'g':
        selectTool('fill');
        break;
      case 'l':
        selectTool('line');
        break;
      case 'r':
        selectTool('rect');
        break;
      case 'i':
        selectTool('eyedropper');
        break;
      case 'm':
        mirrorX = !mirrorX;
        break;
      case 'n':
        mirrorY = !mirrorY;
        break;
      case '+':
      case '=':
        zoom(1);
        break;
      case '-':
        zoom(-1);
        break;
      default:
        break;
    }
  }

  onMount(() => {
    renderAll();
    window.addEventListener('keydown', handleKeydown);
  });

  onDestroy(() => {
    stopPlay();
    window.removeEventListener('keydown', handleKeydown);
  });
</script>

<div
  class="pixel-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onClose();
  }}
  onkeydown={() => undefined}
  tabindex="-1"
>
  <div
    class="pixel-dialog"
    role="dialog"
    aria-modal="true"
    aria-label={ui.title}
    tabindex="-1"
    data-testid="pixel-editor"
    data-zoom={zoomPercent}
    data-tool={tool}
    data-mirror-x={mirrorX}
    data-mirror-y={mirrorY}
    data-frame-index={frameIndex}
    data-frame-count={frames.length}
    data-color={color}
  >
    <header class="pixel-head">
      <div>
        <h2>{ui.title}</h2>
        <p>{ui.subtitle}</p>
      </div>
      <span class="pixel-shortcut">{ui.shortcutHint}</span>
      <button
        type="button"
        class="icon-btn small"
        aria-label={ui.cancel}
        title={ui.cancel}
        data-testid="pixel-close"
        onclick={onClose}
      >
        <Icon name="close" size={16} />
      </button>
    </header>

    <div class="pixel-body">
      <aside class="pixel-rail">
        <div class="tool-grid">
          {#each TOOLS as item (item)}
            <button
              type="button"
              class="pixel-tool {tool === item ? 'active' : ''}"
              data-testid="pixel-tool-{item}"
              aria-pressed={tool === item}
              title={ui[item]}
              aria-label={ui[item]}
              onclick={() => selectTool(item)}
            >
              <Icon
                name={item === 'pencil'
                  ? 'brush'
                  : item === 'eraser'
                    ? 'eraser'
                    : item === 'fill'
                      ? 'bucket'
                      : item === 'line'
                        ? 'line'
                        : item === 'rect'
                          ? 'rect'
                          : 'eyedropper'}
                size={16}
              />
              <span>{ui[item]}</span>
            </button>
          {/each}
        </div>
        <div class="toggle-row">
          <button
            type="button"
            class="pixel-toggle {mirrorX ? 'active' : ''}"
            data-testid="pixel-mirror-x"
            aria-pressed={mirrorX}
            onclick={() => (mirrorX = !mirrorX)}
          >
            {ui.mirrorX}
          </button>
          <button
            type="button"
            class="pixel-toggle {mirrorY ? 'active' : ''}"
            data-testid="pixel-mirror-y"
            aria-pressed={mirrorY}
            onclick={() => (mirrorY = !mirrorY)}
          >
            {ui.mirrorY}
          </button>
          <button
            type="button"
            class="pixel-toggle {onion ? 'active' : ''}"
            data-testid="pixel-onion"
            aria-pressed={onion}
            onclick={() => {
              onion = !onion;
              renderAll();
            }}
          >
            {ui.onion}
          </button>
          <button
            type="button"
            class="pixel-toggle {showGrid ? 'active' : ''}"
            data-testid="pixel-grid"
            aria-pressed={showGrid}
            onclick={() => (showGrid = !showGrid)}
          >
            {lang === 'fa' ? 'شبکه' : 'Grid'}
          </button>
        </div>
        <div class="undo-row">
          <button
            type="button"
            class="pixel-mini"
            data-testid="pixel-undo"
            disabled={stats.undo === 0}
            onclick={undo}
          >
            {lang === 'fa' ? 'واگرد' : 'Undo'}
          </button>
          <button
            type="button"
            class="pixel-mini"
            data-testid="pixel-redo"
            disabled={stats.redo === 0}
            onclick={redo}
          >
            {lang === 'fa' ? 'دوباره' : 'Redo'}
          </button>
        </div>

        <section class="palette-box">
          <div class="palette-head">
            <span>{ui.palette}</span>
            <div class="palette-tabs">
              {#each Object.keys(PALETTES) as key (key)}
                <button
                  type="button"
                  class="palette-tab {paletteKey === key ? 'active' : ''}"
                  data-testid="palette-{key}"
                  onclick={() => selectPalette(key)}
                >
                  {lang === 'fa' ? PALETTES[key]?.name : paletteNamesEn[key]}
                </button>
              {/each}
            </div>
          </div>
          <div class="swatches" data-testid="pixel-palette">
            {#each paletteColors as swatch (swatch)}
              <button
                type="button"
                class="swatch {color === swatch ? 'active' : ''}"
                style="background: {swatch}"
                data-color={swatch}
                aria-label={swatch}
                onclick={() => (color = swatch)}
              ></button>
            {/each}
          </div>
          <button type="button" class="pixel-mini wide" data-testid="pixel-extract-palette" onclick={extractPalette}>
            {ui.extractPalette}
          </button>
          <label class="color-picker">
            <span>{lang === 'fa' ? 'رنگ دلخواه' : 'Custom color'}</span>
            <input
              type="color"
              value={color}
              data-testid="pixel-color-input"
              oninput={(event) => (color = event.currentTarget.value)}
            />
          </label>
        </section>

        <div class="zoom-row">
          <button type="button" class="pixel-mini" data-testid="pixel-zoom-out" onclick={() => zoom(-1)}>
            {ui.zoomOut}
          </button>
          <span dir="ltr" data-testid="pixel-zoom-label">{zoomPercent}%</span>
          <button type="button" class="pixel-mini" data-testid="pixel-zoom-in" onclick={() => zoom(1)}>
            {ui.zoomIn}
          </button>
        </div>
      </aside>

      <main class="pixel-stage">
        <div class="stage-toolbar">
          <button
            type="button"
            class="pixel-mini play {playing ? 'active' : ''}"
            data-testid="pixel-play"
            disabled={frames.length <= 1}
            onclick={togglePlay}
          >
            <Icon name={playing ? 'stop' : 'play'} size={13} />
            <span>{playing ? ui.stop : ui.play}</span>
          </button>
          <label class="fps-field">
            <span>{ui.fps}</span>
            <input
              type="range"
              min="1"
              max="24"
              value={fps}
              data-testid="pixel-fps"
              oninput={(event) => (fps = Number(event.currentTarget.value))}
            />
            <b dir="ltr">{fps}</b>
          </label>
          <label class="loop-field">
            <input
              type="checkbox"
              checked={loopMode === 'loop'}
              data-testid="pixel-loop"
              onchange={(event) => (loopMode = event.currentTarget.checked ? 'loop' : 'once')}
            />
            <span>{ui.loop}</span>
          </label>
          <span class="coords" dir="ltr">{hoverX >= 0 ? `${hoverX}, ${hoverY}` : '—'}</span>
        </div>
        <div class="canvas-scroll">
          <div
            class="pixel-frame"
            style="width: {W * pixelSize}px; height: {H * pixelSize}px"
            data-testid="pixel-canvas-wrap"
          >
            <canvas
              bind:this={canvasEl}
              class="pixel-canvas"
              style="width: {W * pixelSize}px; height: {H * pixelSize}px"
              data-testid="pixel-canvas"
              onpointerdown={onPointerDown}
              onpointermove={onPointerMove}
              onpointerup={onPointerUp}
              onpointercancel={onPointerUp}
              onpointerleave={() => {
                hoverX = -1;
                hoverY = -1;
              }}
            ></canvas>
            {#if showGrid && pixelSize >= 6}
              <div
                class="pixel-grid"
                style="--cell: {pixelSize}px"
                aria-hidden="true"
              ></div>
            {/if}
            {#if mirrorX}
              <div class="mirror-line vertical" aria-hidden="true"></div>
            {/if}
            {#if mirrorY}
              <div class="mirror-line horizontal" aria-hidden="true"></div>
            {/if}
          </div>
        </div>
        <div class="frame-strip" data-testid="pixel-frames">
          <div class="frame-list">
            {#each frameList as index (index)}
              <button
                type="button"
                class="frame-btn {frameIndex === index ? 'active' : ''}"
                data-testid="pixel-frame-{index}"
                aria-label="{ui.frames} {index + 1}"
                onclick={() => selectFrame(index)}
              >
                <span>{index + 1}</span>
              </button>
            {/each}
          </div>
          <div class="frame-actions">
            <button type="button" class="pixel-mini" data-testid="pixel-add-frame" onclick={() => addFrame(false)}>
              {ui.addFrame}
            </button>
            <button type="button" class="pixel-mini" data-testid="pixel-duplicate-frame" onclick={() => addFrame(true)}>
              {ui.duplicateFrame}
            </button>
            <button
              type="button"
              class="pixel-mini"
              data-testid="pixel-delete-frame"
              disabled={frames.length <= 1}
              onclick={deleteFrame}
            >
              {ui.deleteFrame}
            </button>
          </div>
        </div>
      </main>

      <aside class="pixel-preview">
        <span class="preview-label">{lang === 'fa' ? 'پیش‌نمایش' : 'Preview'}</span>
        <div class="preview-box">
          <canvas bind:this={thumbEl} class="thumb" data-testid="pixel-preview"></canvas>
        </div>
        <div
          class="pixel-stats"
          data-testid="pixel-stats"
          data-drawn={stats.drawn}
          data-colors={stats.colors}
          data-undo={stats.undo}
          data-redo={stats.redo}
          data-frames={frames.length}
        >
          <span dir="ltr">{W}×{H}</span>
          <span dir="ltr">{frames.length} {ui.frames}</span>
          <span dir="ltr">{stats.drawn} px</span>
        </div>
        <label class="name-field">
          <span>{ui.nameLabel}</span>
          <input type="text" bind:value={name} placeholder={ui.defaultName} data-testid="pixel-name" />
        </label>
        {#if saveError}
          <p class="pixel-error" role="alert">{saveError}</p>
        {/if}
        <div class="preview-actions">
          <button type="button" class="btn-secondary" data-testid="pixel-cancel" onclick={onClose}>
            {ui.cancel}
          </button>
          <button
            type="button"
            class="btn-primary"
            data-testid="pixel-save"
            disabled={saving}
            onclick={() => void saveSprite()}
          >
            {saving ? ui.saving : ui.save}
          </button>
        </div>
      </aside>
    </div>
  </div>
</div>

<style>
  .pixel-backdrop {
    position: fixed;
    inset: 0;
    z-index: 85;
    display: grid;
    place-items: center;
    padding: 18px;
    background: rgb(5 7 12 / 0.78);
    backdrop-filter: blur(5px);
  }
  .pixel-dialog {
    width: min(1120px, 100%);
    height: min(86vh, 760px);
    display: flex;
    flex-direction: column;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: 0 26px 80px rgb(0 0 0 / 0.5);
    overflow: hidden;
    outline: none;
  }
  .pixel-head {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
  }
  .pixel-head > div:first-child {
    min-width: 0;
  }
  .pixel-head h2 {
    margin: 0;
    font-size: 16px;
  }
  .pixel-head p {
    margin: 2px 0 0;
    color: var(--muted);
    font-size: 11px;
  }
  .pixel-shortcut {
    flex: 1;
    color: var(--muted);
    font-size: 10px;
    text-align: end;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pixel-body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 188px 1fr 166px;
  }
  .pixel-rail,
  .pixel-preview {
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow-y: auto;
    background: rgb(255 255 255 / 0.015);
  }
  .pixel-rail {
    border-inline-end: 1px solid var(--border);
  }
  .pixel-preview {
    border-inline-start: 1px solid var(--border);
  }
  .tool-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px;
  }
  .pixel-tool {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    padding: 6px 4px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 9.5px;
    cursor: pointer;
  }
  .pixel-tool.active {
    border-color: transparent;
    background: linear-gradient(180deg, #62b1ff, #3f93f2);
    color: #081221;
    font-weight: 700;
  }
  .toggle-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .pixel-toggle,
  .pixel-mini {
    min-height: 26px;
    padding: 0 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 10px;
    cursor: pointer;
  }
  .pixel-toggle.active {
    border-color: transparent;
    background: rgb(255 176 32 / 0.2);
    color: #ffd28a;
    font-weight: 700;
  }
  .pixel-mini:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .pixel-mini.wide {
    width: 100%;
  }
  .undo-row {
    display: flex;
    gap: 5px;
  }
  .undo-row .pixel-mini {
    flex: 1;
  }
  .palette-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 4px;
  }
  .palette-head {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 10.5px;
    color: var(--muted);
  }
  .palette-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }
  .palette-tab {
    min-height: 22px;
    padding: 0 6px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 9.5px;
    cursor: pointer;
  }
  .palette-tab.active {
    border-color: transparent;
    background: rgb(98 177 255 / 0.22);
    color: #bfe0ff;
  }
  .swatches {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 4px;
  }
  .swatch {
    aspect-ratio: 1;
    border-radius: 6px;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.18);
  }
  .swatch.active {
    border-color: #ffffff;
    transform: scale(1.08);
  }
  .color-picker {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 10px;
    color: var(--muted);
  }
  .color-picker input {
    width: 34px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
  }
  .zoom-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    font-size: 10.5px;
    color: var(--muted);
  }
  .pixel-stage {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
  }
  .stage-toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    font-size: 10.5px;
    color: var(--muted);
  }
  .pixel-mini.play {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .pixel-mini.play.active {
    border-color: transparent;
    background: rgb(98 177 255 / 0.22);
    color: #bfe0ff;
  }
  .fps-field,
  .loop-field {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .fps-field input {
    width: 74px;
  }
  .coords {
    margin-inline-start: auto;
    font-variant-numeric: tabular-nums;
  }
  .canvas-scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: grid;
    place-items: center;
    border-radius: 12px;
    border: 1px solid var(--border);
    background:
      repeating-conic-gradient(rgb(255 255 255 / 0.045) 0% 25%, transparent 0% 50%) 50% / 16px 16px,
      var(--bg);
  }
  .pixel-frame {
    position: relative;
    flex: none;
  }
  .pixel-canvas {
    display: block;
    image-rendering: pixelated;
    cursor: crosshair;
    touch-action: none;
  }
  .pixel-grid {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background-image:
      linear-gradient(to right, rgb(255 255 255 / 0.16) 1px, transparent 1px),
      linear-gradient(to bottom, rgb(255 255 255 / 0.16) 1px, transparent 1px);
    background-size: var(--cell) var(--cell);
  }
  .mirror-line {
    position: absolute;
    pointer-events: none;
    background: rgb(98 177 255 / 0.55);
  }
  .mirror-line.vertical {
    top: 0;
    bottom: 0;
    left: 50%;
    width: 1px;
  }
  .mirror-line.horizontal {
    left: 0;
    right: 0;
    top: 50%;
    height: 1px;
  }
  .frame-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .frame-list {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }
  .frame-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .frame-btn.active {
    border-color: transparent;
    background: linear-gradient(180deg, #62b1ff, #3f93f2);
    color: #081221;
    font-weight: 700;
  }
  .frame-actions {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }
  .preview-label {
    font-size: 10.5px;
    color: var(--muted);
    font-weight: 700;
  }
  .preview-box {
    width: 100%;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: 10px;
    border: 1px solid var(--border);
    background:
      repeating-conic-gradient(rgb(255 255 255 / 0.05) 0% 25%, transparent 0% 50%) 50% / 14px 14px,
      var(--bg);
    overflow: hidden;
  }
  .thumb {
    width: 100%;
    height: 100%;
    max-width: 132px;
    max-height: 132px;
    image-rendering: pixelated;
  }
  .pixel-stats {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 10px;
    color: var(--muted);
  }
  .name-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 10px;
    color: var(--muted);
  }
  .name-field input {
    height: 28px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    padding: 0 7px;
    font: inherit;
    font-size: 11px;
  }
  .pixel-error {
    margin: 0;
    color: var(--danger, #ff6b6b);
    font-size: 10px;
  }
  .preview-actions {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .btn-primary,
  .btn-secondary {
    min-height: 32px;
    padding: 0 10px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-primary {
    border-color: transparent;
    background: linear-gradient(180deg, #ffc24d, #ffb020);
    color: #1b1200;
  }
  .btn-primary:disabled {
    opacity: 0.5;
  }
  .icon-btn.small {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  @media (max-width: 980px) {
    .pixel-body {
      grid-template-columns: 160px 1fr 140px;
    }
  }
</style>
