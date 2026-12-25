<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import { createRenderer, type RendererKind, type SceneRenderer } from './renderer';
  import {
    clampZoom,
    stepZoom,
    zoomAround,
    type CameraState,
  } from './viewport';

  interface Props {
    lang: Lang;
    gridVisible: boolean;
    sceneWidth?: number;
    sceneHeight?: number;
    onZoomChange?: (zoom: number) => void;
    onRendererReady?: (kind: RendererKind) => void;
  }

  let {
    lang,
    gridVisible,
    sceneWidth = 960,
    sceneHeight = 540,
    onZoomChange,
    onRendererReady,
  }: Props = $props();

  let wrapperEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let renderer: SceneRenderer | null = null;

  let rendererKind = $state<RendererKind>('canvas2d');
  let zoom = $state(1);
  let offsetX = $state(0);
  let offsetY = $state(0);
  let cssWidth = $state(1);
  let cssHeight = $state(1);
  let dragging = $state(false);

  let pendingFrame = 0;
  let lastPointerX = 0;
  let lastPointerY = 0;

  function scheduleRender(): void {
    if (pendingFrame) return;
    pendingFrame = requestAnimationFrame(() => {
      pendingFrame = 0;
      renderNow();
    });
  }

  function renderNow(): void {
    if (!renderer) return;
    const camera: CameraState = { zoom, offsetX, offsetY };
    renderer.render({ camera, gridVisible, sceneWidth, sceneHeight });
  }

  function notifyZoom(): void {
    onZoomChange?.(zoom);
  }

  function applyZoom(next: number): void {
    zoom = clampZoom(next);
    notifyZoom();
    scheduleRender();
  }

  export function zoomIn(): void {
    applyZoom(stepZoom(zoom, 1));
  }

  export function zoomOut(): void {
    applyZoom(stepZoom(zoom, -1));
  }

  export function resetView(): void {
    zoom = 1;
    offsetX = 0;
    offsetY = 0;
    notifyZoom();
    scheduleRender();
  }

  function onPointerDown(event: PointerEvent): void {
    if (event.button !== 0 && event.button !== 1) return;
    const target = event.currentTarget;
    if (target instanceof HTMLElement) {
      target.setPointerCapture(event.pointerId);
    }
    dragging = true;
    lastPointerX = event.clientX;
    lastPointerY = event.clientY;
    event.preventDefault();
  }

  function onPointerMove(event: PointerEvent): void {
    if (!dragging) return;
    offsetX += event.clientX - lastPointerX;
    offsetY += event.clientY - lastPointerY;
    lastPointerX = event.clientX;
    lastPointerY = event.clientY;
    scheduleRender();
  }

  function onPointerUp(event: PointerEvent): void {
    if (!dragging) return;
    dragging = false;
    const target = event.currentTarget;
    if (target instanceof HTMLElement && target.hasPointerCapture(event.pointerId)) {
      target.releasePointerCapture(event.pointerId);
    }
  }

  onMount(() => {
    const wrapper = wrapperEl;
    const canvas = canvasEl;
    if (!wrapper || !canvas) return;

    const params = new URLSearchParams(window.location.search);
    const force2d =
      params.get('renderer') === '2d' || params.get('renderer') === 'canvas2d';
    renderer = createRenderer(canvas, force2d);
    rendererKind = renderer.kind;
    onRendererReady?.(renderer.kind);
    notifyZoom();

    const resize = (): void => {
      const rect = wrapper.getBoundingClientRect();
      cssWidth = Math.max(1, rect.width);
      cssHeight = Math.max(1, rect.height);
      renderer?.resize(cssWidth, cssHeight, window.devicePixelRatio || 1);
      scheduleRender();
    };
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(wrapper);

    const onWheel = (event: WheelEvent): void => {
      event.preventDefault();
      const rect = canvas.getBoundingClientRect();
      const cursorX = event.clientX - rect.left;
      const cursorY = event.clientY - rect.top;
      const direction = event.deltaY < 0 ? 1 : -1;
      const nextZoom = stepZoom(zoom, direction);
      const nextCamera = zoomAround(
        { zoom, offsetX, offsetY },
        cssWidth,
        cssHeight,
        sceneWidth,
        sceneHeight,
        cursorX,
        cursorY,
        nextZoom,
      );
      zoom = nextCamera.zoom;
      offsetX = nextCamera.offsetX;
      offsetY = nextCamera.offsetY;
      notifyZoom();
      scheduleRender();
    };
    wrapper.addEventListener('wheel', onWheel, { passive: false });

    return () => {
      wrapper.removeEventListener('wheel', onWheel);
      observer.disconnect();
      if (pendingFrame) cancelAnimationFrame(pendingFrame);
      renderer?.destroy();
      renderer = null;
    };
  });

  $effect(() => {
    // Track viewport/grid props and repaint on change (coalesced by rAF).
    void cssWidth;
    void cssHeight;
    void gridVisible;
    void sceneWidth;
    void sceneHeight;
    void rendererKind;
    if (renderer) scheduleRender();
  });
</script>

<div
  class="canvas-shell {dragging ? 'grabbing' : ''}"
  bind:this={wrapperEl}
  data-renderer={rendererKind}
  role="application"
  aria-label={COPY[lang].editor.editorHint}
  title={COPY[lang].editor.editorHint}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onpointercancel={onPointerUp}
>
  <canvas class="scene-canvas" bind:this={canvasEl}></canvas>
</div>

<style>
  .canvas-shell {
    position: fixed;
    inset: 0;
    z-index: 0;
    background: #14161d;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  .canvas-shell.grabbing {
    cursor: grabbing;
  }

  .scene-canvas {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }
</style>
