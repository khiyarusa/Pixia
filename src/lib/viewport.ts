// Editor viewport math (UI/viewport only — project IR stays in Rust).
export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 8;

/** Pixel-perfect integer zoom levels are included (1x..8x). */
export const ZOOM_STEPS: readonly number[] = [
  0.1, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4, 5, 6, 8,
];

export interface CameraState {
  zoom: number;
  offsetX: number;
  offsetY: number;
}

export function clampZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) return 1;
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

export function nearestZoomIndex(zoom: number): number {
  let best = 0;
  let bestDistance = Number.POSITIVE_INFINITY;
  for (let i = 0; i < ZOOM_STEPS.length; i += 1) {
    const step = ZOOM_STEPS[i];
    if (step === undefined) continue;
    const distance = Math.abs(step - zoom);
    if (distance < bestDistance) {
      bestDistance = distance;
      best = i;
    }
  }
  return best;
}

export function stepZoom(zoom: number, direction: 1 | -1): number {
  const index = nearestZoomIndex(zoom);
  const nextIndex = Math.min(ZOOM_STEPS.length - 1, Math.max(0, index + direction));
  return ZOOM_STEPS[nextIndex] ?? zoom;
}

export function screenToWorld(
  camera: CameraState,
  viewportW: number,
  viewportH: number,
  sceneW: number,
  sceneH: number,
  screenX: number,
  screenY: number,
): { x: number; y: number } {
  return {
    x: (screenX - viewportW / 2 - camera.offsetX) / camera.zoom + sceneW / 2,
    y: (screenY - viewportH / 2 - camera.offsetY) / camera.zoom + sceneH / 2,
  };
}

export function worldToScreen(
  camera: CameraState,
  viewportW: number,
  viewportH: number,
  sceneW: number,
  sceneH: number,
  worldX: number,
  worldY: number,
): { x: number; y: number } {
  return {
    x: viewportW / 2 + camera.offsetX + (worldX - sceneW / 2) * camera.zoom,
    y: viewportH / 2 + camera.offsetY + (worldY - sceneH / 2) * camera.zoom,
  };
}

/** Zooms keeping the world point under the cursor fixed on screen. */
export function zoomAround(
  camera: CameraState,
  viewportW: number,
  viewportH: number,
  sceneW: number,
  sceneH: number,
  cursorX: number,
  cursorY: number,
  nextZoom: number,
): CameraState {
  const zoom = clampZoom(nextZoom);
  const world = screenToWorld(
    camera,
    viewportW,
    viewportH,
    sceneW,
    sceneH,
    cursorX,
    cursorY,
  );
  return {
    zoom,
    offsetX: cursorX - viewportW / 2 - (world.x - sceneW / 2) * zoom,
    offsetY: cursorY - viewportH / 2 - (world.y - sceneH / 2) * zoom,
  };
}

export function formatZoom(zoom: number): string {
  return `${Math.round(zoom * 100)}%`;
}
