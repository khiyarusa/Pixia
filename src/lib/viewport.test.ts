import { describe, expect, it } from 'vitest';
import { assert, double, property } from 'fast-check';
import {
  MAX_ZOOM,
  MIN_ZOOM,
  ZOOM_STEPS,
  clampZoom,
  formatZoom,
  screenToWorld,
  stepZoom,
  worldToScreen,
  zoomAround,
  type CameraState,
} from './viewport';

describe('editor viewport math', () => {
  it('clamps zoom between 10% and 800% and includes integer levels', () => {
    expect(clampZoom(0)).toBe(MIN_ZOOM);
    expect(clampZoom(99)).toBe(MAX_ZOOM);
    expect(clampZoom(Number.NaN)).toBe(1);
    for (const integer of [1, 2, 3, 4, 5, 6, 8]) {
      expect(ZOOM_STEPS).toContain(integer);
    }
  });

  it('steps zoom through the pinned ladder at both ends', () => {
    expect(stepZoom(0.1, -1)).toBe(0.1);
    expect(stepZoom(8, 1)).toBe(8);
    expect(stepZoom(1, 1)).toBe(1.25);
    expect(stepZoom(1, -1)).toBe(0.75);
    expect(stepZoom(1.1, 1)).toBe(1.25);
  });

  it('formats zoom percentages as Latin digits in numeric readouts', () => {
    expect(formatZoom(1)).toBe('100%');
    expect(formatZoom(0.1)).toBe('10%');
    expect(formatZoom(8)).toBe('800%');
  });

  it('screenToWorld and worldToScreen are inverses', () => {
    const camera: CameraState = { zoom: 1.5, offsetX: 40, offsetY: -30 };
    const world = screenToWorld(camera, 1280, 800, 960, 540, 420, 310);
    const screen = worldToScreen(camera, 1280, 800, 960, 540, world.x, world.y);
    expect(screen.x).toBeCloseTo(420, 5);
    expect(screen.y).toBeCloseTo(310, 5);
  });

  it('fast-check: zoomAround keeps the world point under the cursor fixed', () => {
    const finite = double({ min: -2000, max: 2000, noNaN: true, noDefaultInfinity: true });
    const zoomArb = double({ min: MIN_ZOOM, max: MAX_ZOOM, noNaN: true, noDefaultInfinity: true });
    assert(
      property(
        finite,
        finite,
        finite,
        finite,
        zoomArb,
        (cursorX, cursorY, offsetX, offsetY, nextZoom) => {
          const camera: CameraState = { zoom: 1, offsetX, offsetY };
          const before = screenToWorld(camera, 1280, 800, 960, 540, cursorX, cursorY);
          const zoomed = zoomAround(camera, 1280, 800, 960, 540, cursorX, cursorY, nextZoom);
          const after = screenToWorld(zoomed, 1280, 800, 960, 540, cursorX, cursorY);
          expect(after.x).toBeCloseTo(before.x, 4);
          expect(after.y).toBeCloseTo(before.y, 4);
          expect(zoomed.zoom).toBeGreaterThanOrEqual(MIN_ZOOM);
          expect(zoomed.zoom).toBeLessThanOrEqual(MAX_ZOOM);
          return true;
        },
      ),
      { numRuns: 100 },
    );
  });
});
