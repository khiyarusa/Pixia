<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang, type ToolId } from './i18n';
  import { createRenderer, type RendererKind, type SceneRenderer } from './renderer';
  import type {
    WorldRect,
    RenderSprite,
    RenderOverlayFill,
    RenderOverlayLine,
  } from './renderer';
  import {
    clampZoom,
    screenToWorld,
    stepZoom,
    worldToScreen,
    zoomAround,
    type CameraState,
  } from './viewport';
  import type {
    ChangeEventDto,
    CommandDto,
    EnemyAiDto,
    EntityDto,
    ProjectDto,
    SceneDto,
    SpriteDto,
    TileCellDto,
    TileLayerDto,
    TilePropertiesDto,
    TransformDto,
  } from './bridge';
  import { assetUrl } from './assets';
  import { TILE_GRID, tilePath } from './sceneConst';

  interface Props {
    lang: Lang;
    project: ProjectDto | null;
    images: ReadonlyMap<string, HTMLImageElement>;
    events: ChangeEventDto[];
    gridVisible: boolean;
    tool: ToolId;
    activeLayerId: number | null;
    activeTile: number;
    snapEnabled: boolean;
    selection: number[];
    onChangeSelection: (ids: number[]) => void;
    onApply: (
      commands: CommandDto[],
      labelFa: string,
      labelEn: string,
    ) => Promise<void>;
    onTilePick: (tile: number) => void;
    placePulse?: {
      x: number;
      y: number;
      width: number;
      height: number;
      nonce: number;
    } | null;
    onZoomChange?: (zoom: number) => void;
    onRendererReady?: (kind: RendererKind) => void;
    agentCursor?: {
      x: number;
      y: number;
      visible: boolean;
      nonce: number;
    } | null;
    animationPreview?: {
      url: string;
      frames: number;
      frame: number;
      prevFrame: number | null;
      onion: boolean;
      anchorEntityId: number | null;
    } | null;
    showCameraFrame?: boolean;
    waypointEditing?: boolean;
  }

  let {
    lang,
    project,
    images,
    events,
    gridVisible,
    tool,
    activeLayerId,
    activeTile,
    snapEnabled,
    selection,
    onChangeSelection,
    onApply,
    onTilePick,
    placePulse = null,
    onZoomChange,
    onRendererReady,
    agentCursor = null,
    animationPreview = null,
    showCameraFrame = false,
    waypointEditing = false,
  }: Props = $props();

  const labels = $derived(COPY[lang].editor);

  function cmdPair(key:
    | 'cmdMove'
    | 'cmdResize'
    | 'cmdRotate'
    | 'cmdPaint'
    | 'cmdErase'
    | 'cmdFill'
    | 'cmdPlace'
    | 'cmdDelete'): [string, string] {
    return [COPY.fa.editor[key], COPY.en.editor[key]];
  }

  interface EntityVisual {
    id: number;
    sceneId: number;
    name: string;
    x: number;
    y: number;
    width: number;
    height: number;
    rotation: number;
    opacity: number;
    tint: string;
    url: string;
    naturalW: number;
    naturalH: number;
    cropX: number;
    cropY: number;
    cropW: number;
    cropH: number;
    scaleX: number;
    scaleY: number;
    transform: TransformDto;
    sprite: SpriteDto | null;
  }

  type ResizeHandle = 'nw' | 'ne' | 'sw' | 'se';

  type Interaction =
    | {
        kind: 'pan';
        startClientX: number;
        startClientY: number;
        startOffsetX: number;
        startOffsetY: number;
      }
    | {
        kind: 'move';
        startWorldX: number;
        startWorldY: number;
        anchorOrigX: number;
        anchorOrigY: number;
        originals: Array<{ id: number; x: number; y: number }>;
      }
    | {
        kind: 'resize';
        handle: ResizeHandle;
        entityId: number;
        fixedX: number;
        fixedY: number;
        naturalWidth: number;
        naturalHeight: number;
      }
    | {
        kind: 'rotate';
        entityId: number;
        centerX: number;
        centerY: number;
        startAngle: number;
        originalRotation: number;
      }
    | { kind: 'marquee'; startX: number; startY: number }
    | {
        kind: 'brush' | 'rect';
        erase: boolean;
        startCell: TileCellDto;
        lastCell: TileCellDto;
        sceneId: number;
        layerId: number;
        tileSize: number;
        cells: Map<string, TileCellDto>;
      };

  let wrapperEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let previewCanvasEl = $state<HTMLCanvasElement | null>(null);
  let minimapEl = $state<HTMLCanvasElement | null>(null);
  let renderer: SceneRenderer | null = null;

  let rendererKind = $state<RendererKind>('canvas2d');
  let zoom = $state(1);
  let offsetX = $state(0);
  let offsetY = $state(0);
  let cssWidth = $state(1);
  let cssHeight = $state(1);
  let isPanning = $state(false);
  let spaceDown = $state(false);

  let movePreview = $state<{ dx: number; dy: number } | null>(null);
  let resizePreview = $state<{
    id: number;
    x: number;
    y: number;
    scaleX: number;
    scaleY: number;
  } | null>(null);
  let rotatePreview = $state<{ id: number; rotation: number } | null>(null);
  let marquee = $state<{ x1: number; y1: number; x2: number; y2: number } | null>(
    null,
  );
  let previewCells = $state<TileCellDto[]>([]);
  let hoverCell = $state<{ x: number; y: number } | null>(null);

  let interaction: Interaction | null = null;
  let pendingFrame = 0;
  let pendingDirty: WorldRect | null = null;
  let fullRedrawPending = true;
  let hasRendered = false;
  let lastPanClient = { x: 0, y: 0 };

  const activeScene = $derived<SceneDto | null>(project?.scenes[0] ?? null);
  const activeLayer = $derived<TileLayerDto | null>(
    activeScene?.layers.find((layer) => layer.id === activeLayerId) ??
      activeScene?.layers[0] ??
      null,
  );

  function cameraState(): CameraState {
    return { zoom, offsetX, offsetY };
  }

  function sceneDims(): { width: number; height: number } {
    return activeScene
      ? { width: activeScene.size.width, height: activeScene.size.height }
      : { width: 960, height: 540 };
  }

  function unionRects(a: WorldRect, b: WorldRect): WorldRect {
    const x = Math.min(a.x, b.x);
    const y = Math.min(a.y, b.y);
    const x2 = Math.max(a.x + a.width, b.x + b.width);
    const y2 = Math.max(a.y + a.height, b.y + b.height);
    return { x, y, width: x2 - x, height: y2 - y };
  }

  function requestRender(dirty: WorldRect | null = null): void {
    if (dirty === null) {
      fullRedrawPending = true;
      pendingDirty = null;
    } else if (!fullRedrawPending) {
      pendingDirty = pendingDirty ? unionRects(pendingDirty, dirty) : dirty;
    }
    scheduleRender();
  }

  function scheduleRender(): void {
    if (pendingFrame) return;
    pendingFrame = requestAnimationFrame(() => {
      pendingFrame = 0;
      renderNow();
    });
  }

  function renderNow(): void {
    if (!renderer) return;
    const dims = sceneDims();
    const dirty = fullRedrawPending || !hasRendered ? null : pendingDirty;
    renderer.render({
      camera: cameraState(),
      gridVisible,
      sceneWidth: dims.width,
      sceneHeight: dims.height,
      images,
      tiles: tileVisuals,
      foregroundTiles: foregroundTileVisuals,
      sprites: entityVisuals.map((visual) => ({
        url: visual.url,
        x: visual.x,
        y: visual.y,
        width: visual.width,
        height: visual.height,
        rotation: visual.rotation,
        opacity: visual.opacity,
        tint: visual.tint,
        cropX: visual.cropX,
        cropY: visual.cropY,
        cropW: visual.cropW,
        cropH: visual.cropH,
      })),
      overlayFills: overlay.fills,
      overlayLines: overlay.lines,
      dirtyWorld: dirty,
    });
    hasRendered = true;
    fullRedrawPending = false;
    pendingDirty = null;
    wrapperEl?.setAttribute('data-camera-x', offsetX.toFixed(1));
    wrapperEl?.setAttribute('data-camera-y', offsetY.toFixed(1));
    drawAnimationPreview();
    drawMinimap();
  }

  function clearPreviewAttributes(): void {
    if (!wrapperEl) return;
    wrapperEl.removeAttribute('data-anim-preview');
    wrapperEl.removeAttribute('data-anim-preview-frame');
    wrapperEl.removeAttribute('data-anim-preview-prev');
    wrapperEl.removeAttribute('data-anim-preview-onion');
    wrapperEl.removeAttribute('data-anim-preview-scale');
    wrapperEl.removeAttribute('data-anim-preview-world-width');
  }

  function drawAnimationPreview(): void {
    const canvas = previewCanvasEl;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const width = Math.max(1, Math.round(cssWidth * dpr));
    const height = Math.max(1, Math.round(cssHeight * dpr));
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cssWidth, cssHeight);
    const preview = animationPreview;
    if (!preview) {
      clearPreviewAttributes();
      return;
    }
    const image = images.get(preview.url);
    if (!image || image.naturalWidth === 0 || image.naturalHeight === 0) {
      clearPreviewAttributes();
      return;
    }
    const frameCount = Math.max(1, Math.floor(preview.frames));
    const frameW = image.naturalWidth / frameCount;
    const frameH = image.naturalHeight;
    const dims = sceneDims();
    let worldX = dims.width / 2 - frameW / 2;
    let worldY = dims.height / 2 - frameH / 2;
    let worldW = frameW;
    let worldH = frameH;
    if (preview.anchorEntityId !== null) {
      const visual = entityVisuals.find((item) => item.id === preview.anchorEntityId);
      if (visual) {
        worldX = visual.x;
        worldY = visual.y;
        worldW = visual.width;
        worldH = visual.height;
      }
    }
    const a = worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      worldX,
      worldY,
    );
    const b = worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      worldX + worldW,
      worldY + worldH,
    );
    const dx = a.x;
    const dy = a.y;
    const dw = Math.max(1, b.x - a.x);
    const dh = Math.max(1, b.y - a.y);
    ctx.imageSmoothingEnabled = false;
    const drawFrame = (frame: number, alpha: number): void => {
      const clamped = Math.max(0, Math.min(frameCount - 1, Math.floor(frame)));
      ctx.globalAlpha = alpha;
      ctx.drawImage(image, clamped * frameW, 0, frameW, frameH, dx, dy, dw, dh);
    };
    const hasOnion =
      preview.onion &&
      preview.prevFrame !== null &&
      preview.prevFrame !== preview.frame;
    if (hasOnion && preview.prevFrame !== null) {
      drawFrame(preview.prevFrame, 0.34);
    }
    drawFrame(preview.frame, 1);
    ctx.globalAlpha = 1;
    ctx.strokeStyle = 'rgba(98, 177, 255, 0.9)';
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 3]);
    ctx.strokeRect(dx + 0.5, dy + 0.5, Math.max(1, dw - 1), Math.max(1, dh - 1));
    ctx.setLineDash([]);
    wrapperEl?.setAttribute('data-anim-preview', 'true');
    wrapperEl?.setAttribute('data-anim-preview-frame', String(preview.frame));
    wrapperEl?.setAttribute('data-anim-preview-prev', String(preview.prevFrame ?? -1));
    wrapperEl?.setAttribute('data-anim-preview-onion', String(hasOnion));
    wrapperEl?.setAttribute('data-anim-preview-scale', String(zoom));
    wrapperEl?.setAttribute('data-anim-preview-world-width', String(worldW));
  }

  function minimapPointFromEvent(event: PointerEvent): { x: number; y: number } | null {
    const canvas = minimapEl;
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    return {
      x: Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width)),
      y: Math.max(0, Math.min(1, (event.clientY - rect.top) / rect.height)),
    };
  }

  function jumpFromMinimap(event: PointerEvent): void {
    event.stopPropagation();
    const point = minimapPointFromEvent(event);
    const dims = sceneDims();
    if (!point) return;
    const worldX = point.x * dims.width;
    const worldY = point.y * dims.height;
    offsetX = -(worldX - dims.width / 2) * zoom;
    offsetY = -(worldY - dims.height / 2) * zoom;
    requestRender(null);
  }

  function drawMinimap(): void {
    const canvas = minimapEl;
    const scene = activeScene;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const width = 140;
    const height = 78;
    const pixelW = Math.round(width * dpr);
    const pixelH = Math.round(height * dpr);
    if (canvas.width !== pixelW || canvas.height !== pixelH) {
      canvas.width = pixelW;
      canvas.height = pixelH;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = '#12141b';
    ctx.fillRect(0, 0, width, height);
    if (!scene || !project) return;
    const scale = Math.min(width / scene.size.width, height / scene.size.height);
    const drawW = scene.size.width * scale;
    const drawH = scene.size.height * scale;
    const ox = (width - drawW) / 2;
    const oy = (height - drawH) / 2;
    ctx.fillStyle = scene.background ?? '#1e2230';
    ctx.fillRect(ox, oy, drawW, drawH);
    const tileColors: Record<number, string> = {
      1: '#5fa85f',
      2: '#e05d5d',
      3: '#4da3ff',
      4: '#d7a54c',
      5: '#c9a27a',
      6: '#6f7d95',
      7: '#b07a4a',
      8: '#ffd24a',
      9: '#38d6c4',
      10: '#38d67a',
      11: '#1d5c8a',
      12: '#9c6a3a',
      13: '#5fa966',
      14: '#5fa966',
    };
    let huge = false;
    for (const layer of scene.layers) {
      for (const chunk of layer.chunks) {
        if (chunk.cells.length > 4000) huge = true;
      }
    }
    for (const layer of scene.layers) {
      if (!layer.visible || layer.kind === 'collision') continue;
      if (huge) {
        ctx.fillStyle = layer.kind === 'foreground' ? 'rgba(255,255,255,0.22)' : 'rgba(120,200,140,0.28)';
        for (const chunk of layer.chunks) {
          ctx.fillRect(
            ox + chunk.x * 32 * layer.tileSize * scale,
            oy + chunk.y * 32 * layer.tileSize * scale,
            Math.max(1, 32 * layer.tileSize * scale),
            Math.max(1, 32 * layer.tileSize * scale),
          );
        }
        continue;
      }
      for (const chunk of layer.chunks) {
        for (const cell of chunk.cells) {
          if (cell.tile === 0) continue;
          ctx.fillStyle = tileColors[cell.tile] ?? '#8b94ad';
          const wx = (chunk.x * 32 + cell.x) * layer.tileSize;
          const wy = (chunk.y * 32 + cell.y) * layer.tileSize;
          ctx.fillRect(
            ox + wx * scale,
            oy + wy * scale,
            Math.max(1, layer.tileSize * scale),
            Math.max(1, layer.tileSize * scale),
          );
        }
      }
    }
    ctx.fillStyle = '#ffcf5c';
    for (const visual of entityVisuals) {
      ctx.fillRect(
        ox + visual.x * scale,
        oy + visual.y * scale,
        Math.max(2, visual.width * scale),
        Math.max(2, visual.height * scale),
      );
    }
    const cam = cameraState();
    const tl = screenToWorld(cam, cssWidth, cssHeight, scene.size.width, scene.size.height, 0, 0);
    const br = screenToWorld(
      cam,
      cssWidth,
      cssHeight,
      scene.size.width,
      scene.size.height,
      cssWidth,
      cssHeight,
    );
    const vx = Math.max(0, Math.min(scene.size.width, Math.min(tl.x, br.x)));
    const vy = Math.max(0, Math.min(scene.size.height, Math.min(tl.y, br.y)));
    const vw = Math.min(scene.size.width - vx, Math.abs(br.x - tl.x));
    const vh = Math.min(scene.size.height - vy, Math.abs(br.y - tl.y));
    ctx.strokeStyle = '#5fd0ff';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(
      ox + vx * scale,
      oy + vy * scale,
      Math.max(2, vw * scale),
      Math.max(2, vh * scale),
    );
    wrapperEl?.setAttribute('data-minimap', 'true');
  }

  function notifyZoom(): void {
    onZoomChange?.(zoom);
  }

  function applyZoom(next: number): void {
    zoom = clampZoom(next);
    notifyZoom();
    requestRender(null);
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
    requestRender(null);
  }

  export function clientToWorldPoint(
    clientX: number,
    clientY: number,
  ): { x: number; y: number } {
    return worldFromClient(clientX, clientY);
  }

  export function captureScreenshot(): string {
    requestRender(null);
    renderNow();
    return canvasEl?.toDataURL('image/png') ?? '';
  }

  let cameraAnimation = 0;
  /** Smooth camera flight to a world point (used by the AI agent). */
  export function focusWorldPoint(worldX: number, worldY: number): void {
    const dims = sceneDims();
    const targetOffsetX = -(worldX - dims.width / 2) * zoom;
    const targetOffsetY = -(worldY - dims.height / 2) * zoom;
    const startX = offsetX;
    const startY = offsetY;
    const started = performance.now();
    const duration = 260;
    if (cameraAnimation) cancelAnimationFrame(cameraAnimation);
    const reduce =
      typeof window !== 'undefined' &&
      window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    if (reduce) {
      offsetX = targetOffsetX;
      offsetY = targetOffsetY;
      requestRender(null);
      return;
    }
    const step = (now: number): void => {
      const t = Math.min(1, (now - started) / duration);
      const ease = 1 - (1 - t) * (1 - t) * (1 - t);
      offsetX = startX + (targetOffsetX - startX) * ease;
      offsetY = startY + (targetOffsetY - startY) * ease;
      requestRender(null);
      if (t < 1) cameraAnimation = requestAnimationFrame(step);
      else cameraAnimation = 0;
    };
    cameraAnimation = requestAnimationFrame(step);
  }

  const agentCursorBox = $derived.by(() => {
    if (!agentCursor?.visible) return null;
    return clientFromWorld(agentCursor.x, agentCursor.y);
  });

  const entityVisuals = $derived.by<EntityVisual[]>(() => {
    const scene = activeScene;
    if (!scene || !project) return [];
    const visuals: EntityVisual[] = [];
    for (const entity of scene.entities) {
      const transform = entity.components.find(
        (component): component is TransformDto => component.type === 'transform',
      );
      const sprite = entity.components.find(
        (component): component is SpriteDto => component.type === 'sprite',
      );
      if (!transform) continue;
      const asset =
        sprite && sprite.asset !== null
          ? project.assets.find((item) => item.id === sprite.asset)
          : undefined;
      const url = asset ? assetUrl(asset.path) : undefined;
      if (!url) continue;
      const image = images.get(url);
      const frames = Math.max(1, Math.floor(asset?.frames ?? 1));
      const naturalW = (image?.naturalWidth ?? 128) / frames;
      const naturalH = image?.naturalHeight ?? 128;
      let x = transform.x;
      let y = transform.y;
      let rotation = transform.rotation;
      let scaleX = transform.scaleX;
      let scaleY = transform.scaleY;
      if (movePreview && selection.includes(entity.id)) {
        x += movePreview.dx;
        y += movePreview.dy;
      }
      if (resizePreview && resizePreview.id === entity.id) {
        x = resizePreview.x;
        y = resizePreview.y;
        scaleX = resizePreview.scaleX;
        scaleY = resizePreview.scaleY;
      }
      if (rotatePreview && rotatePreview.id === entity.id) {
        rotation = rotatePreview.rotation;
      }
      visuals.push({
        id: entity.id,
        sceneId: scene.id,
        name: entity.name,
        x,
        y,
        width: naturalW * scaleX,
        height: naturalH * scaleY,
        rotation,
        opacity: sprite?.opacity ?? 1,
        tint: sprite?.tint ?? '#ffffff',
        url,
        naturalW,
        naturalH,
        cropX: 0,
        cropY: 0,
        cropW: 1 / frames,
        cropH: 1,
        scaleX,
        scaleY,
        transform,
        sprite: sprite ?? null,
      });
    }
    return visuals;
  });

  const DEFAULT_TILE_PROPS: Record<number, TilePropertiesDto> = {
    0: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    1: {
      solid: true,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    2: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: true,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    3: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: true,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    4: {
      solid: false,
      oneWay: true,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
  };

  function tilePropertiesFor(tile: number): TilePropertiesDto {
    const override = project?.tileProperties?.find((entry) => entry.tile === tile)?.properties;
    if (override) return override;
    const known = DEFAULT_TILE_PROPS[tile];
    if (known) return known;
    if (tile === 0) return DEFAULT_TILE_PROPS[0]!;
    return { ...DEFAULT_TILE_PROPS[1]! };
  }

  interface WorldView {
    x: number;
    y: number;
    width: number;
    height: number;
  }

  function visibleWorldView(): WorldView {
    const dims = sceneDims();
    const cam = cameraState();
    const a = screenToWorld(cam, cssWidth, cssHeight, dims.width, dims.height, 0, 0);
    const b = screenToWorld(
      cam,
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      cssWidth,
      cssHeight,
    );
    const pad = 64;
    return {
      x: Math.min(a.x, b.x) - pad,
      y: Math.min(a.y, b.y) - pad,
      width: Math.abs(b.x - a.x) + pad * 2,
      height: Math.abs(b.y - a.y) + pad * 2,
    };
  }

  function intersects(a: WorldView, x: number, y: number, width: number, height: number): boolean {
    return (
      x + width >= a.x &&
      x <= a.x + a.width &&
      y + height >= a.y &&
      y <= a.y + a.height
    );
  }

  function buildTileVisuals(foreground: boolean): RenderSprite[] {
    const scene = activeScene;
    if (!scene || !project) return [];
    const out: RenderSprite[] = [];
    const view = visibleWorldView();
    if (!foreground) {
      const backgroundAsset = project.assets.find((asset) =>
        asset.path.endsWith('background.png'),
      );
      const backgroundUrl = backgroundAsset ? assetUrl(backgroundAsset.path) : undefined;
      if (backgroundUrl) {
        out.push({
          url: backgroundUrl,
          x: 0,
          y: 0,
          width: scene.size.width,
          height: scene.size.height,
          opacity: 0.92,
          tint: '#ffffff',
        });
      }
    }
    for (const layer of scene.layers) {
      if (!layer.visible || layer.kind === 'collision') continue;
      if ((layer.kind === 'foreground') !== foreground) continue;
      const tileSize = layer.tileSize;
      const opacity = Math.min(1, Math.max(0, layer.opacity ?? 1));
      for (const chunk of layer.chunks) {
        const chunkWorldX = chunk.x * 32 * tileSize;
        const chunkWorldY = chunk.y * 32 * tileSize;
        if (!intersects(view, chunkWorldX, chunkWorldY, 32 * tileSize, 32 * tileSize)) {
          continue;
        }
        for (const cell of chunk.cells) {
          const path = tilePath(cell.tile);
          const url = path ? assetUrl(path) : undefined;
          if (!url) continue;
          const worldX = (chunk.x * 32 + cell.x) * tileSize;
          const worldY = (chunk.y * 32 + cell.y) * tileSize;
          if (!intersects(view, worldX, worldY, tileSize, tileSize)) continue;
          out.push({
            url,
            x: worldX,
            y: worldY,
            width: tileSize,
            height: tileSize,
            opacity,
            tint: '#ffffff',
          });
        }
      }
    }
    return out;
  }

  const tileVisuals = $derived.by<RenderSprite[]>(() => buildTileVisuals(false));
  const foregroundTileVisuals = $derived.by<RenderSprite[]>(() => buildTileVisuals(true));

  function cellDirtyRect(cells: TileCellDto[], tileSize: number): WorldRect {
    let minX = Number.POSITIVE_INFINITY;
    let minY = Number.POSITIVE_INFINITY;
    let maxX = Number.NEGATIVE_INFINITY;
    let maxY = Number.NEGATIVE_INFINITY;
    for (const cell of cells) {
      minX = Math.min(minX, cell.x);
      minY = Math.min(minY, cell.y);
      maxX = Math.max(maxX, cell.x);
      maxY = Math.max(maxY, cell.y);
    }
    if (!Number.isFinite(minX)) {
      return { x: 0, y: 0, width: 1, height: 1 };
    }
    return {
      x: minX * tileSize,
      y: minY * tileSize,
      width: (maxX - minX + 1) * tileSize,
      height: (maxY - minY + 1) * tileSize,
    };
  }

  interface HandlePositions {
    nw: { x: number; y: number };
    ne: { x: number; y: number };
    sw: { x: number; y: number };
    se: { x: number; y: number };
    rotate: { x: number; y: number };
  }

  function handlePositions(visual: EntityVisual): HandlePositions {
    const topX = visual.x + visual.width / 2;
    return {
      nw: { x: visual.x, y: visual.y },
      ne: { x: visual.x + visual.width, y: visual.y },
      sw: { x: visual.x, y: visual.y + visual.height },
      se: { x: visual.x + visual.width, y: visual.y + visual.height },
      rotate: { x: topX, y: visual.y - 28 / zoom },
    };
  }

  const overlay = $derived.by<{
    fills: RenderOverlayFill[];
    lines: RenderOverlayLine[];
  }>(() => {
    const fills: RenderOverlayFill[] = [];
    const lines: RenderOverlayLine[] = [];
    const scene = activeScene;
    if (!scene) return { fills, lines };

    // Collision layer cells visible as translucent squares.
    for (const layer of scene.layers) {
      if (layer.kind !== 'collision' || !layer.visible) continue;
      const ts = layer.tileSize;
      for (const chunk of layer.chunks) {
        for (const cell of chunk.cells) {
          fills.push({
            rect: {
              x: (chunk.x * 32 + cell.x) * ts,
              y: (chunk.y * 32 + cell.y) * ts,
              width: ts,
              height: ts,
            },
            color: '#ff5d5d',
            alpha: 0.26,
          });
        }
      }
    }

    // Tile property overlays painted visibly on the active layer.
    if (activeLayer && activeLayer.visible && activeLayer.kind !== 'collision') {
      const ts = activeLayer.tileSize;
      const marker = 6 / zoom;
      for (const chunk of activeLayer.chunks) {
        for (const cell of chunk.cells) {
          if (cell.tile === 0) continue;
          const props = tilePropertiesFor(cell.tile);
          const x = (chunk.x * 32 + cell.x) * ts;
          const y = (chunk.y * 32 + cell.y) * ts;
          const rect = { x, y, width: ts, height: ts };
          if (props.hazard) {
            fills.push({ rect, color: '#ff4d5e', alpha: 0.28 });
          }
          if (props.trigger) {
            fills.push({ rect, color: '#43d67a', alpha: 0.18 });
          }
          if (props.ice) {
            fills.push({ rect, color: '#9fe8ff', alpha: 0.3 });
          }
          if (props.oneWay) {
            lines.push({ x1: x, y1: y + 3, x2: x + ts, y2: y + 3, color: '#59d6ff', alpha: 0.95 });
          }
          if (props.ladder) {
            lines.push({ x1: x + ts * 0.3, y1: y, x2: x + ts * 0.3, y2: y + ts, color: '#ffa94d', alpha: 0.95 });
            lines.push({ x1: x + ts * 0.7, y1: y, x2: x + ts * 0.7, y2: y + ts, color: '#ffa94d', alpha: 0.95 });
            lines.push({ x1: x + ts * 0.3, y1: y + ts * 0.5, x2: x + ts * 0.7, y2: y + ts * 0.5, color: '#ffa94d', alpha: 0.95 });
          }
          if (props.slope === 'upRight') {
            lines.push({ x1: x, y1: y + ts, x2: x + ts, y2: y, color: '#ffd166', alpha: 0.95 });
          } else if (props.slope === 'upLeft') {
            lines.push({ x1: x, y1: y, x2: x + ts, y2: y + ts, color: '#ffd166', alpha: 0.95 });
          }
          if (Math.abs(props.conveyor) > 0.01) {
            const midY = y + ts * 0.5;
            lines.push({ x1: x + 5, y1: midY, x2: x + ts - 5, y2: midY, color: '#c792ff', alpha: 0.95 });
            const tipX = props.conveyor > 0 ? x + ts - 5 : x + 5;
            const back = props.conveyor > 0 ? -7 : 7;
            lines.push({ x1: tipX, y1: midY, x2: tipX + back, y2: midY - 5, color: '#c792ff', alpha: 0.95 });
            lines.push({ x1: tipX, y1: midY, x2: tipX + back, y2: midY + 5, color: '#c792ff', alpha: 0.95 });
          }
          if (props.solid) {
            fills.push({
              rect: { x: x + 2, y: y + 2, width: marker, height: marker },
              color: '#f6c177',
              alpha: 0.7,
            });
          }
        }
      }
    }

    // Transient tile paint / rectangle preview.
    const layerTs = activeLayer?.tileSize ?? TILE_GRID;
    for (const cell of previewCells) {
      fills.push({
        rect: {
          x: cell.x * layerTs,
          y: cell.y * layerTs,
          width: layerTs,
          height: layerTs,
        },
        color: cell.tile === 0 ? '#ff5d5d' : '#ffb020',
        alpha: cell.tile === 0 ? 0.42 : 0.5,
      });
    }

    // Hover cell outline for tile tools.
    if (
      hoverCell &&
      activeLayer &&
      tool !== 'select' &&
      tool !== 'fill' &&
      tool !== 'eyedropper'
    ) {
      const ts = activeLayer.tileSize;
      const x1 = hoverCell.x * ts;
      const y1 = hoverCell.y * ts;
      const x2 = x1 + ts;
      const y2 = y1 + ts;
      const c = tool === 'eraser' ? '#ff5d5d' : '#ffb020';
      lines.push({ x1, y1, x2, y2: y1, color: c, alpha: 0.9 });
      lines.push({ x1: x2, y1, x2, y2, color: c, alpha: 0.9 });
      lines.push({ x1: x2, y1: y2, x2: x1, y2, color: c, alpha: 0.9 });
      lines.push({ x1, y1: y2, x2, y2: y1, color: c, alpha: 0.9 });
    }

    // Marquee band.
    if (marquee) {
      const x1 = Math.min(marquee.x1, marquee.x2);
      const x2 = Math.max(marquee.x1, marquee.x2);
      const y1 = Math.min(marquee.y1, marquee.y2);
      const y2 = Math.max(marquee.y1, marquee.y2);
      fills.push({
        rect: { x: x1, y: y1, width: x2 - x1, height: y2 - y1 },
        color: '#4da3ff',
        alpha: 0.14,
      });
      const c = '#4da3ff';
      lines.push({ x1, y1, x2, y2: y1, color: c, alpha: 0.9 });
      lines.push({ x1: x2, y1, x2, y2, color: c, alpha: 0.9 });
      lines.push({ x1: x2, y1: y2, x2: x1, y2, color: c, alpha: 0.9 });
      lines.push({ x1, y1: y2, x2, y2: y1, color: c, alpha: 0.9 });
    }

    // Waypoint patrol path hints for the selected enemy brain (stage 25).
    if (selection.length === 1) {
      const selected = scene.entities.find((entity) => entity.id === selection[0]);
      const ai = selected?.components.find(
        (component): component is EnemyAiDto => component.type === 'enemyAi',
      );
      const transform = selected?.components.find(
        (component): component is TransformDto => component.type === 'transform',
      );
      if (ai?.waypoints?.length && transform) {
        const pathColor = '#ffd166';
        let prevX = transform.x + 16;
        let prevY = transform.y + 16;
        for (const waypoint of ai.waypoints) {
          lines.push({
            x1: prevX,
            y1: prevY,
            x2: waypoint.x,
            y2: waypoint.y,
            color: pathColor,
            alpha: 0.9,
          });
          const size = 5 / zoom;
          fills.push({
            rect: {
              x: waypoint.x - size,
              y: waypoint.y - size,
              width: size * 2,
              height: size * 2,
            },
            color: pathColor,
            alpha: 1,
          });
          prevX = waypoint.x;
          prevY = waypoint.y;
        }
      }
    }

    // Selection outlines + transform handles.
    const selectedVisuals = entityVisuals.filter((visual) =>
      selection.includes(visual.id),
    );
    const hs = 4 / zoom;
    for (const visual of selectedVisuals) {
      const x1 = visual.x;
      const y1 = visual.y;
      const x2 = visual.x + visual.width;
      const y2 = visual.y + visual.height;
      const c = '#4da3ff';
      lines.push({ x1, y1, x2, y2: y1, color: c, alpha: 0.95 });
      lines.push({ x1: x2, y1, x2, y2, color: c, alpha: 0.95 });
      lines.push({ x1: x2, y1: y2, x2: x1, y2, color: c, alpha: 0.95 });
      lines.push({ x1, y1: y2, x2, y2: y1, color: c, alpha: 0.95 });
    }
    if (tool === 'select' && selectedVisuals.length === 1 && selectedVisuals[0]) {
      const visual = selectedVisuals[0];
      const handles = handlePositions(visual);
      const topCenter = { x: visual.x + visual.width / 2, y: visual.y };
      lines.push({
        x1: topCenter.x,
        y1: topCenter.y,
        x2: handles.rotate.x,
        y2: handles.rotate.y,
        color: '#4da3ff',
        alpha: 0.75,
      });
      for (const handle of [
        handles.nw,
        handles.ne,
        handles.sw,
        handles.se,
        handles.rotate,
      ]) {
        fills.push({
          rect: {
            x: handle.x - hs,
            y: handle.y - hs,
            width: hs * 2,
            height: hs * 2,
          },
          color: '#4da3ff',
          alpha: 1,
        });
      }
    }
    return { fills, lines };
  });

  function worldFromClient(clientX: number, clientY: number): { x: number; y: number } {
    const rect = wrapperEl?.getBoundingClientRect();
    const localX = rect ? clientX - rect.left : clientX;
    const localY = rect ? clientY - rect.top : clientY;
    const dims = sceneDims();
    return screenToWorld(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      localX,
      localY,
    );
  }

  function clientFromWorld(worldX: number, worldY: number): { x: number; y: number } {
    const dims = sceneDims();
    return worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      worldX,
      worldY,
    );
  }

  const pulseBox = $derived.by(() => {
    if (!placePulse) return null;
    const dims = sceneDims();
    const a = worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      placePulse.x,
      placePulse.y,
    );
    const b = worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      placePulse.x + placePulse.width,
      placePulse.y + placePulse.height,
    );
    return {
      left: a.x,
      top: a.y,
      width: Math.max(8, b.x - a.x),
      height: Math.max(8, b.y - a.y),
      nonce: placePulse.nonce,
    };
  });

  const cameraPreviewBox = $derived.by(() => {
    if (!showCameraFrame) return null;
    const scene = activeScene;
    if (!scene) return null;
    const settings = scene.camera;
    let zoom = Math.max(0.25, Math.min(4, settings?.zoom ?? 1));
    const findTransform = (entity: EntityDto) =>
      entity.components.find(
        (component): component is TransformDto => component.type === 'transform',
      );
    const followed =
      scene.entities.find((entity) =>
        entity.components.some(
          (component) =>
            component.type === 'platformerMotor' || component.type === 'topDownMotor',
        ),
      ) ?? scene.entities[0];
    let focusX: number | null = null;
    let focusY: number | null = null;
    let sumX = 0;
    let sumY = 0;
    let sumW = 0;
    let followedHasTarget = false;
    for (const entity of scene.entities) {
      const target = entity.components.find(
        (component): component is { type: 'cameraTarget'; weight: number; lookahead: number } =>
          component.type === 'cameraTarget',
      );
      if (!target) continue;
      if (entity.id === followed?.id) followedHasTarget = true;
      if (target.weight <= 0) continue;
      const tr = findTransform(entity);
      if (!tr) continue;
      sumX += (tr.x + 16) * target.weight;
      sumY += (tr.y + 16) * target.weight;
      sumW += target.weight;
    }
    const followedTransform = followed ? findTransform(followed) : undefined;
    if (followedTransform && !followedHasTarget) {
      sumX += followedTransform.x + 16;
      sumY += followedTransform.y + 16;
      sumW += 1;
    }
    if (sumW > 0) {
      focusX = sumX / sumW;
      focusY = sumY / sumW;
    } else if (followedTransform) {
      focusX = followedTransform.x + 16;
      focusY = followedTransform.y + 16;
    }
    if (focusX !== null && focusY !== null && settings?.zoomZones) {
      for (const zone of settings.zoomZones) {
        if (
          focusX >= zone.x &&
          focusX <= zone.x + zone.width &&
          focusY >= zone.y &&
          focusY <= zone.y + zone.height
        ) {
          zoom = Math.max(0.25, Math.min(4, zone.zoom));
          break;
        }
      }
    }
    const viewW = 960 / zoom;
    const viewH = 540 / zoom;
    let camX = 0;
    let camY = 0;
    if ((settings?.follow ?? true) && focusX !== null && focusY !== null) {
      camX = focusX - viewW * 0.5;
      camY = focusY - viewH * 0.5;
      if (settings?.bounds ?? true) {
        const maxX = Math.max(0, scene.size.width - viewW);
        const maxY = Math.max(0, scene.size.height - viewH);
        if (settings?.pixelPerfect ?? true) {
          camX = Math.max(0, Math.min(Math.floor(maxX), camX));
          camY = Math.max(0, Math.min(Math.floor(maxY), camY));
        } else {
          camX = Math.max(0, Math.min(maxX, camX));
          camY = Math.max(0, Math.min(maxY, camY));
        }
      }
    }
    if (settings?.pixelPerfect ?? true) {
      camX = Math.round(camX);
      camY = Math.round(camY);
    }
    const dims = sceneDims();
    const a = worldToScreen(cameraState(), cssWidth, cssHeight, dims.width, dims.height, camX, camY);
    const b = worldToScreen(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      camX + viewW,
      camY + viewH,
    );
    return {
      left: Math.min(a.x, b.x),
      top: Math.min(a.y, b.y),
      width: Math.abs(b.x - a.x),
      height: Math.abs(b.y - a.y),
      rect: `${camX.toFixed(1)},${camY.toFixed(1)},${viewW.toFixed(1)},${viewH.toFixed(1)}`,
    };
  });

  $effect(() => {
    const rect = cameraPreviewBox?.rect ?? null;
    if (rect) wrapperEl?.setAttribute('data-camera-preview-rect', rect);
    else wrapperEl?.removeAttribute('data-camera-preview-rect');
  });

  function worldToCell(
    world: { x: number; y: number },
    layer: TileLayerDto,
  ): { x: number; y: number } | null {
    const scene = activeScene;
    if (!scene) return null;
    const cols = Math.ceil(scene.size.width / layer.tileSize);
    const rows = Math.ceil(scene.size.height / layer.tileSize);
    const x = Math.floor(world.x / layer.tileSize);
    const y = Math.floor(world.y / layer.tileSize);
    if (x < 0 || y < 0 || x >= cols || y >= rows) return null;
    return { x, y };
  }

  function getTile(layer: TileLayerDto, x: number, y: number): number {
    const cx = Math.floor(x / 32);
    const cy = Math.floor(y / 32);
    const lx = x % 32;
    const ly = y % 32;
    const chunk = layer.chunks.find((item) => item.x === cx && item.y === cy);
    if (!chunk) return 0;
    return chunk.cells.find((cell) => cell.x === lx && cell.y === ly)?.tile ?? 0;
  }

  function cellKey(x: number, y: number): string {
    return `${x},${y}`;
  }

  function lineCells(
    from: { x: number; y: number },
    to: { x: number; y: number },
    tile: number,
  ): TileCellDto[] {
    const dx = to.x - from.x;
    const dy = to.y - from.y;
    const steps = Math.max(Math.abs(dx), Math.abs(dy));
    const cells: TileCellDto[] = [];
    if (steps === 0) return [{ x: from.x, y: from.y, tile }];
    for (let i = 0; i <= steps; i += 1) {
      const x = Math.round(from.x + (dx * i) / steps);
      const y = Math.round(from.y + (dy * i) / steps);
      cells.push({ x, y, tile });
    }
    return cells;
  }

  function rectCells(
    from: { x: number; y: number },
    to: { x: number; y: number },
    tile: number,
  ): TileCellDto[] {
    const x0 = Math.min(from.x, to.x);
    const x1 = Math.max(from.x, to.x);
    const y0 = Math.min(from.y, to.y);
    const y1 = Math.max(from.y, to.y);
    const cells: TileCellDto[] = [];
    for (let y = y0; y <= y1; y += 1) {
      for (let x = x0; x <= x1; x += 1) {
        cells.push({ x, y, tile });
      }
    }
    return cells;
  }

  function capturePointer(event: PointerEvent): void {
    const target = event.currentTarget;
    if (target instanceof HTMLElement && !target.hasPointerCapture(event.pointerId)) {
      target.setPointerCapture(event.pointerId);
    }
  }

  function releasePointer(event: PointerEvent): void {
    const target = event.currentTarget;
    if (target instanceof HTMLElement && target.hasPointerCapture(event.pointerId)) {
      target.releasePointerCapture(event.pointerId);
    }
  }

  function updateHover(world: { x: number; y: number } | null): void {
    if (!activeLayer || !world || tool === 'select' || tool === 'fill' || tool === 'eyedropper') {
      if (hoverCell) {
        const oldDirty = cellDirtyRect(
          [{ x: hoverCell.x, y: hoverCell.y, tile: 1 }],
          activeLayer?.tileSize ?? TILE_GRID,
        );
        hoverCell = null;
        requestRender(oldDirty);
      }
      return;
    }
    const cell = worldToCell(world, activeLayer);
    if (cell?.x === hoverCell?.x && cell?.y === hoverCell?.y) return;
    const ts = activeLayer.tileSize;
    const oldDirty = hoverCell
      ? cellDirtyRect([{ x: hoverCell.x, y: hoverCell.y, tile: 1 }], ts)
      : null;
    hoverCell = cell;
    const newDirty = cell
      ? cellDirtyRect([{ x: cell.x, y: cell.y, tile: 1 }], ts)
      : null;
    if (oldDirty && newDirty) requestRender(unionRects(oldDirty, newDirty));
    else if (oldDirty) requestRender(oldDirty);
    else if (newDirty) requestRender(newDirty);
  }

  function handlePointerDown(event: PointerEvent): void {
    if (!wrapperEl) return;
    const rect = wrapperEl.getBoundingClientRect();
    const localX = event.clientX - rect.left;
    const localY = event.clientY - rect.top;
    const world = worldFromClient(event.clientX, event.clientY);

    const wantsPan = event.button === 1 || (event.button === 0 && spaceDown);
    if (wantsPan) {
      interaction = {
        kind: 'pan',
        startClientX: event.clientX,
        startClientY: event.clientY,
        startOffsetX: offsetX,
        startOffsetY: offsetY,
      };
      isPanning = true;
      capturePointer(event);
      event.preventDefault();
      return;
    }
    if (event.button !== 0) return;
    if (!activeScene || !project) return;

    if (tool === 'select') {
      if (waypointEditing && selection.length === 1) {
        const selected = activeScene.entities.find((entity) => entity.id === selection[0]);
        const ai = selected?.components.find(
          (component): component is EnemyAiDto => component.type === 'enemyAi',
        );
        if (selected && ai) {
          let x = world.x;
          let y = world.y;
          if (snapEnabled) {
            x = Math.round(x / TILE_GRID) * TILE_GRID;
            y = Math.round(y / TILE_GRID) * TILE_GRID;
          }
          const next = [...(ai.waypoints ?? []), { x, y }];
          const pair = cmdPair('cmdPlace');
          void onApply(
            [{ type: 'setAiWaypoints', entity: selected.id, waypoints: next }],
            pair[0],
            pair[1],
          ).catch(() => undefined);
          return;
        }
      }
      const selectedVisuals = entityVisuals.filter((visual) =>
        selection.includes(visual.id),
      );
      if (selectedVisuals.length === 1 && selectedVisuals[0]) {
        const visual = selectedVisuals[0];
        const handles = handlePositions(visual);
        const corners: Array<[ResizeHandle, { x: number; y: number }]> = [
          ['nw', handles.nw],
          ['ne', handles.ne],
          ['sw', handles.sw],
          ['se', handles.se],
        ];
        const near = (worldPoint: { x: number; y: number }): boolean => {
          const screenPoint = clientFromWorld(worldPoint.x, worldPoint.y);
          return Math.hypot(screenPoint.x - localX, screenPoint.y - localY) <= 11;
        };
        if (near(handles.rotate)) {
          const centerX = visual.x + visual.width / 2;
          const centerY = visual.y + visual.height / 2;
          interaction = {
            kind: 'rotate',
            entityId: visual.id,
            centerX,
            centerY,
            startAngle: Math.atan2(world.y - centerY, world.x - centerX),
            originalRotation: visual.rotation,
          };
          rotatePreview = { id: visual.id, rotation: visual.rotation };
          capturePointer(event);
          return;
        }
        for (const [handle, position] of corners) {
          if (near(position)) {
            const fixed =
              handle === 'nw'
                ? handles.se
                : handle === 'ne'
                  ? handles.sw
                  : handle === 'sw'
                    ? handles.ne
                    : handles.nw;
            interaction = {
              kind: 'resize',
              handle,
              entityId: visual.id,
              fixedX: fixed.x,
              fixedY: fixed.y,
              naturalWidth: visual.naturalW,
              naturalHeight: visual.naturalH,
            };
            resizePreview = {
              id: visual.id,
              x: visual.x,
              y: visual.y,
              scaleX: visual.scaleX,
              scaleY: visual.scaleY,
            };
            capturePointer(event);
            return;
          }
        }
      }

      let hit: EntityVisual | null = null;
      for (let i = entityVisuals.length - 1; i >= 0; i -= 1) {
        const visual = entityVisuals[i];
        if (!visual) continue;
        if (
          world.x >= visual.x &&
          world.x <= visual.x + visual.width &&
          world.y >= visual.y &&
          world.y <= visual.y + visual.height
        ) {
          hit = visual;
          break;
        }
      }
      if (hit) {
        if (event.shiftKey) {
          const next = selection.includes(hit.id)
            ? selection.filter((id) => id !== hit.id)
            : [...selection, hit.id];
          onChangeSelection(next);
          return;
        }
        const nextSelection = selection.includes(hit.id) ? selection : [hit.id];
        if (!selection.includes(hit.id)) onChangeSelection(nextSelection);
        const originals = entityVisuals
          .filter((visual) => nextSelection.includes(visual.id))
          .map((visual) => ({ id: visual.id, x: visual.x, y: visual.y }));
        const anchor = originals.find((item) => item.id === hit?.id) ?? originals[0];
        if (!anchor) return;
        interaction = {
          kind: 'move',
          startWorldX: world.x,
          startWorldY: world.y,
          anchorOrigX: anchor.x,
          anchorOrigY: anchor.y,
          originals,
        };
        movePreview = { dx: 0, dy: 0 };
        capturePointer(event);
        requestRender(null);
        return;
      }
      if (!event.shiftKey && selection.length > 0) onChangeSelection([]);
      interaction = { kind: 'marquee', startX: world.x, startY: world.y };
      marquee = { x1: world.x, y1: world.y, x2: world.x, y2: world.y };
      capturePointer(event);
      requestRender(null);
      return;
    }

    if (!activeLayer) return;
    if (activeLayer.locked) return;
    const cell = worldToCell(world, activeLayer);
    if (!cell) return;
    if (tool === 'eyedropper') {
      const picked = getTile(activeLayer, cell.x, cell.y);
      if (picked > 0) onTilePick(picked);
      return;
    }
    if (tool === 'fill') {
      const pair = cmdPair('cmdFill');
      void onApply(
        [
          {
            type: 'fillTiles',
            scene: activeScene.id,
            layer: activeLayer.id,
            startX: cell.x,
            startY: cell.y,
            tile: activeTile,
          },
        ],
        pair[0],
        pair[1],
      ).catch(() => undefined);
      return;
    }
    if (tool === 'brush' || tool === 'eraser' || tool === 'rect') {
      const erase = tool === 'eraser';
      const paintTile = erase ? 0 : activeTile;
      const first: TileCellDto = { x: cell.x, y: cell.y, tile: paintTile };
      interaction = {
        kind: tool === 'rect' ? 'rect' : 'brush',
        erase,
        startCell: first,
        lastCell: first,
        sceneId: activeScene.id,
        layerId: activeLayer.id,
        tileSize: activeLayer.tileSize,
        cells: new Map([[cellKey(cell.x, cell.y), first]]),
      };
      previewCells = [first];
      hoverCell = { x: cell.x, y: cell.y };
      capturePointer(event);
      requestRender(cellDirtyRect([first], activeLayer.tileSize));
    }
  }

  function handlePointerMove(event: PointerEvent): void {
    const world = worldFromClient(event.clientX, event.clientY);
    if (!interaction) {
      updateHover(world);
      return;
    }
    const current = interaction;
    if (current.kind === 'pan') {
      offsetX = current.startOffsetX + (event.clientX - current.startClientX);
      offsetY = current.startOffsetY + (event.clientY - current.startClientY);
      requestRender(null);
      return;
    }
    if (current.kind === 'move') {
      let dx = world.x - current.startWorldX;
      let dy = world.y - current.startWorldY;
      if (snapEnabled) {
        dx =
          Math.round((current.anchorOrigX + dx) / TILE_GRID) * TILE_GRID -
          current.anchorOrigX;
        dy =
          Math.round((current.anchorOrigY + dy) / TILE_GRID) * TILE_GRID -
          current.anchorOrigY;
      }
      movePreview = { dx, dy };
      requestRender(null);
      return;
    }
    if (current.kind === 'resize') {
      let x = Math.min(world.x, current.fixedX);
      let y = Math.min(world.y, current.fixedY);
      let width = Math.max(4, Math.abs(world.x - current.fixedX));
      let height = Math.max(4, Math.abs(world.y - current.fixedY));
      if (snapEnabled) {
        x = Math.round(x / TILE_GRID) * TILE_GRID;
        y = Math.round(y / TILE_GRID) * TILE_GRID;
        width = Math.max(TILE_GRID / 4, Math.round(width / TILE_GRID) * TILE_GRID);
        height = Math.max(TILE_GRID / 4, Math.round(height / TILE_GRID) * TILE_GRID);
      }
      resizePreview = {
        id: current.entityId,
        x,
        y,
        scaleX: width / current.naturalWidth,
        scaleY: height / current.naturalHeight,
      };
      requestRender(null);
      return;
    }
    if (current.kind === 'rotate') {
      const angle = Math.atan2(world.y - current.centerY, world.x - current.centerX);
      let rotation =
        current.originalRotation + ((angle - current.startAngle) * 180) / Math.PI;
      if (snapEnabled) rotation = Math.round(rotation / 15) * 15;
      rotatePreview = { id: current.entityId, rotation };
      requestRender(null);
      return;
    }
    if (current.kind === 'marquee') {
      marquee = { x1: current.startX, y1: current.startY, x2: world.x, y2: world.y };
      requestRender(null);
      return;
    }
    if (current.kind === 'brush' || current.kind === 'rect') {
      const layer = activeScene?.layers.find((item) => item.id === current.layerId);
      if (!layer) return;
      const cell = worldToCell(world, layer);
      if (!cell) return;
      const oldDirty =
        previewCells.length > 0
          ? cellDirtyRect(previewCells, current.tileSize)
          : null;
      const paintTile = current.erase ? 0 : activeTile;
      if (current.kind === 'brush') {
        const segment = lineCells(current.lastCell, cell, paintTile);
        for (const item of segment) {
          current.cells.set(cellKey(item.x, item.y), item);
        }
        current.lastCell = { x: cell.x, y: cell.y, tile: paintTile };
        previewCells = [...current.cells.values()];
      } else {
        previewCells = rectCells(current.startCell, cell, paintTile);
      }
      hoverCell = { x: cell.x, y: cell.y };
      const newDirty = cellDirtyRect(previewCells, current.tileSize);
      if (oldDirty) requestRender(unionRects(oldDirty, newDirty));
      else requestRender(newDirty);
    }
  }

  function finishInteraction(event: PointerEvent, cancelled = false): void {
    if (!interaction) return;
    const current = interaction;
    interaction = null;
    releasePointer(event);
    if (current.kind === 'pan') {
      isPanning = false;
      return;
    }
    if (cancelled) {
      movePreview = null;
      resizePreview = null;
      rotatePreview = null;
      marquee = null;
      previewCells = [];
      requestRender(null);
      return;
    }
    if (current.kind === 'move') {
      const preview = movePreview;
      movePreview = null;
      if (preview && (Math.abs(preview.dx) > 0.001 || Math.abs(preview.dy) > 0.001)) {
        const commands: CommandDto[] = current.originals.map((original) => ({
          type: 'moveEntity',
          entity: original.id,
          x: original.x + preview.dx,
          y: original.y + preview.dy,
        }));
        requestRender(null);
        const pair = cmdPair('cmdMove');
        void onApply(commands, pair[0], pair[1]).catch(() => undefined);
      } else {
        requestRender(null);
      }
      return;
    }
    if (current.kind === 'resize') {
      const preview = resizePreview;
      resizePreview = null;
      if (preview) {
        const commands: CommandDto[] = [
          {
            type: 'setComponentField',
            entity: preview.id,
            kind: 'transform',
            field: 'x',
            value: { type: 'number', value: preview.x },
          },
          {
            type: 'setComponentField',
            entity: preview.id,
            kind: 'transform',
            field: 'y',
            value: { type: 'number', value: preview.y },
          },
          {
            type: 'setComponentField',
            entity: preview.id,
            kind: 'transform',
            field: 'scaleX',
            value: { type: 'number', value: preview.scaleX },
          },
          {
            type: 'setComponentField',
            entity: preview.id,
            kind: 'transform',
            field: 'scaleY',
            value: { type: 'number', value: preview.scaleY },
          },
        ];
        requestRender(null);
        const pair = cmdPair('cmdResize');
        void onApply(commands, pair[0], pair[1]).catch(
          () => undefined,
        );
      } else {
        requestRender(null);
      }
      return;
    }
    if (current.kind === 'rotate') {
      const preview = rotatePreview;
      rotatePreview = null;
      if (preview) {
        const command: CommandDto = {
          type: 'setComponentField',
          entity: preview.id,
          kind: 'transform',
          field: 'rotation',
          value: { type: 'number', value: preview.rotation },
        };
        requestRender(null);
        const pair = cmdPair('cmdRotate');
        void onApply([command], pair[0], pair[1]).catch(
          () => undefined,
        );
      } else {
        requestRender(null);
      }
      return;
    }
    if (current.kind === 'marquee') {
      const rect = marquee;
      marquee = null;
      if (rect && (Math.abs(rect.x2 - rect.x1) > 2 || Math.abs(rect.y2 - rect.y1) > 2)) {
        const x1 = Math.min(rect.x1, rect.x2);
        const x2 = Math.max(rect.x1, rect.x2);
        const y1 = Math.min(rect.y1, rect.y2);
        const y2 = Math.max(rect.y1, rect.y2);
        const ids = entityVisuals
          .filter((visual) => {
            const cx = visual.x + visual.width / 2;
            const cy = visual.y + visual.height / 2;
            return cx >= x1 && cx <= x2 && cy >= y1 && cy <= y2;
          })
          .map((visual) => visual.id);
        onChangeSelection(ids);
      }
      requestRender(null);
      return;
    }
    if (current.kind === 'brush' || current.kind === 'rect') {
      const cells = previewCells.slice();
      const dirty = cellDirtyRect(cells, current.tileSize);
      previewCells = [];
      if (cells.length > 0) {
        requestRender(dirty);
        const command: CommandDto = {
          type: 'paintTiles',
          scene: current.sceneId,
          layer: current.layerId,
          cells,
        };
        const pair = cmdPair(current.erase ? 'cmdErase' : 'cmdPaint');
        void onApply([command], pair[0], pair[1]).catch(() => undefined);
      } else {
        requestRender(null);
      }
    }
  }

  function handlePointerLeave(): void {
    if (!interaction) updateHover(null);
  }

  function handleWheel(event: WheelEvent): void {
    event.preventDefault();
    if (!canvasEl) return;
    const rect = canvasEl.getBoundingClientRect();
    const cursorX = event.clientX - rect.left;
    const cursorY = event.clientY - rect.top;
    const dims = sceneDims();
    const nextZoom = stepZoom(zoom, event.deltaY < 0 ? 1 : -1);
    const nextCamera = zoomAround(
      cameraState(),
      cssWidth,
      cssHeight,
      dims.width,
      dims.height,
      cursorX,
      cursorY,
      nextZoom,
    );
    zoom = nextCamera.zoom;
    offsetX = nextCamera.offsetX;
    offsetY = nextCamera.offsetY;
    notifyZoom();
    requestRender(null);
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
      requestRender(null);
    };
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(wrapper);
    wrapper.addEventListener('wheel', handleWheel, { passive: false });

    const onKeyDown = (event: KeyboardEvent): void => {
      if (event.code !== 'Space') return;
      const target = event.target;
      if (
        target instanceof HTMLElement &&
        ['INPUT', 'TEXTAREA', 'SELECT', 'BUTTON'].includes(target.tagName)
      ) {
        return;
      }
      spaceDown = true;
      event.preventDefault();
    };
    const onKeyUp = (event: KeyboardEvent): void => {
      if (event.code === 'Space') spaceDown = false;
    };
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      wrapper.removeEventListener('wheel', handleWheel);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      observer.disconnect();
      if (pendingFrame) cancelAnimationFrame(pendingFrame);
      renderer?.destroy();
      renderer = null;
    };
  });

  $effect(() => {
    // Change-event driven repaint: tile commands use dirty world rects.
    const scene = activeScene;
    const currentEvents = events;
    const _images = images;
    const layer = activeLayer;
    if (!project || !scene) {
      requestRender(null);
      return;
    }
    let dirty: WorldRect | null = null;
    const onlyTiles =
      currentEvents.length > 0 &&
      currentEvents.every((event) => event.kind === 'tilesPainted');
    if (onlyTiles && layer) {
      let minX = Number.POSITIVE_INFINITY;
      let minY = Number.POSITIVE_INFINITY;
      let maxX = Number.NEGATIVE_INFINITY;
      let maxY = Number.NEGATIVE_INFINITY;
      let valid = true;
      for (const event of currentEvents) {
        if (
          event.sceneId !== scene.id ||
          event.layerId !== layer.id ||
          !event.tiles ||
          event.tiles.length === 0
        ) {
          valid = false;
          break;
        }
        for (const tile of event.tiles) {
          minX = Math.min(minX, tile.x);
          minY = Math.min(minY, tile.y);
          maxX = Math.max(maxX, tile.x);
          maxY = Math.max(maxY, tile.y);
        }
      }
      if (valid && Number.isFinite(minX)) {
        dirty = {
          x: minX * layer.tileSize,
          y: minY * layer.tileSize,
          width: (maxX - minX + 1) * layer.tileSize,
          height: (maxY - minY + 1) * layer.tileSize,
        };
      }
    }
    requestRender(dirty);
  });

  $effect(() => {
    // Full repaint for chrome/selection/tool/grid/image changes.
    void gridVisible;
    void tool;
    void activeLayerId;
    void selection;
    void images;
    void rendererKind;
    void activeTile;
    void animationPreview;
    void waypointEditing;
    requestRender(null);
  });

  function handlePointerUp(event: PointerEvent): void {
    finishInteraction(event);
  }

  function handlePointerCancel(event: PointerEvent): void {
    finishInteraction(event, true);
  }
</script>

<div
  class="canvas-shell {isPanning
    ? 'grabbing'
    : ''} {spaceDown ? 'pan-ready' : ''} {tool !== 'select'
    ? 'tool-paint'
    : ''}"
  bind:this={wrapperEl}
  data-renderer={rendererKind}
  data-active-layer={activeLayer?.kind ?? ''}
  data-layer-locked={activeLayer?.locked ? 'true' : 'false'}
  data-layer-opacity={Math.round((activeLayer?.opacity ?? 1) * 100)}
  data-layer-autotile={activeLayer?.autotile ?? 'none'}
  role="application"
  aria-label={labels.editorHint}
  title={labels.editorHint}
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
  onpointercancel={handlePointerCancel}
  onpointerleave={handlePointerLeave}
>
  <canvas class="scene-canvas" bind:this={canvasEl}></canvas>
  <canvas class="anim-preview-canvas" bind:this={previewCanvasEl} aria-hidden="true"></canvas>
  <canvas
    class="minimap-canvas"
    bind:this={minimapEl}
    data-testid="minimap"
    aria-label={labels.tilemapUi.minimap}
    onpointerdown={jumpFromMinimap}
  ></canvas>
  {#if cameraPreviewBox}
    <div
      class="camera-frame"
      data-testid="camera-preview-frame"
      data-camera-preview="true"
      style="left: {cameraPreviewBox.left}px; top: {cameraPreviewBox.top}px; width: {cameraPreviewBox.width}px; height: {cameraPreviewBox.height}px;"
      aria-hidden="true"
    >
      <span>{labels.cameraUi.previewLabel}</span>
    </div>
  {/if}
  {#if pulseBox}
    {#key pulseBox.nonce}
      <div
        class="place-pulse"
        style="left: {pulseBox.left}px; top: {pulseBox.top}px; width: {pulseBox.width}px; height: {pulseBox.height}px;"
      ></div>
    {/key}
  {/if}
  {#if agentCursorBox && agentCursor}
    <div
      class="agent-cursor"
      data-testid="agent-cursor"
      data-agent-cursor="true"
      style="left: {agentCursorBox.x}px; top: {agentCursorBox.y}px;"
      aria-hidden="true"
    >
      <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
        <path d="M5 3l14 8-6.2 1.6L10 19z" fill="currentColor" stroke="#fff" stroke-width="1.4" />
      </svg>
      <span>{labels.agentCursor}</span>
      {#key agentCursor.nonce}
        <i class="agent-ripple"></i>
      {/key}
    </div>
  {/if}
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

  .canvas-shell.pan-ready {
    cursor: grab;
  }

  .canvas-shell.grabbing {
    cursor: grabbing;
  }

  .canvas-shell.tool-paint {
    cursor: crosshair;
  }

  .canvas-shell.tool-paint.grabbing {
    cursor: grabbing;
  }

  .scene-canvas {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }
  .anim-preview-canvas {
    position: absolute;
    inset: 0;
    z-index: 2;
    width: 100%;
    height: 100%;
    pointer-events: none;
    touch-action: none;
    image-rendering: pixelated;
  }

  .camera-frame {
    position: absolute;
    z-index: 3;
    pointer-events: none;
    border: 2px dashed rgb(95 208 255 / 0.9);
    border-radius: 4px;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.35);
  }
  .camera-frame span {
    position: absolute;
    top: -22px;
    inset-inline-start: 4px;
    padding: 1px 7px;
    border-radius: 999px;
    background: rgb(18 30 44 / 0.92);
    border: 1px solid rgb(95 208 255 / 0.55);
    color: #bfe9ff;
    font-size: 10px;
    white-space: nowrap;
  }
  .minimap-canvas {
    position: absolute;
    left: 50%;
    top: 52px;
    transform: translateX(-50%);
    z-index: 4;
    width: 140px;
    height: 78px;
    border: 1px solid rgb(125 140 175 / 0.55);
    border-radius: 8px;
    background: rgb(18 20 27 / 0.86);
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.35);
    cursor: pointer;
    touch-action: none;
  }

  .agent-cursor {
    position: absolute;
    z-index: 5;
    display: inline-flex;
    align-items: flex-start;
    gap: 2px;
    color: var(--ai, #9b7bff);
    pointer-events: none;
    transform: translate(-4px, -3px);
    transition:
      left 240ms cubic-bezier(0.2, 0.9, 0.3, 1),
      top 240ms cubic-bezier(0.2, 0.9, 0.3, 1);
    filter: drop-shadow(0 2px 6px rgb(0 0 0 / 0.5));
  }
  .agent-cursor span {
    margin-top: 15px;
    margin-inline-start: -2px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--ai, #9b7bff);
    color: #fff;
    font-size: 10px;
    font-weight: 700;
    white-space: nowrap;
  }
  .agent-ripple {
    position: absolute;
    left: 0;
    top: 0;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 2px solid var(--ai, #9b7bff);
    animation: agent-ripple 520ms ease-out forwards;
  }
  @keyframes agent-ripple {
    from {
      opacity: 0.9;
      transform: scale(0.4);
    }
    to {
      opacity: 0;
      transform: scale(3.2);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .agent-cursor,
    .agent-ripple {
      transition: none;
      animation: none;
    }
  }

  .place-pulse {
    position: absolute;
    pointer-events: none;
    border: 2px solid var(--accent);
    border-radius: 8px;
    box-shadow:
      0 0 0 4px rgb(255 176 32 / 0.22),
      0 0 18px rgb(255 176 32 / 0.35);
    animation: place-ring 220ms cubic-bezier(0.2, 1.4, 0.4, 1) forwards;
  }

  @keyframes place-ring {
    0% {
      transform: scale(1.16);
      opacity: 0.95;
    }
    55% {
      transform: scale(0.96);
      opacity: 0.8;
    }
    100% {
      transform: scale(1.04);
      opacity: 0;
    }
  }
</style>
