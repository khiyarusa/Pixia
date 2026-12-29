// Presentation mapping for the CC0 starter tileset (stage 03 basic palette).
// Tile ids live in the Rust IR TileCell; images are licensed CC0 Kenney sprites.
export interface TileSwatch {
  tile: number;
  path: string;
  labelKey:
    | 'tileGrass'
    | 'tileSpike'
    | 'tileGem'
    | 'tileFloor'
    | 'tileWall'
    | 'tileDoor'
    | 'tileTarget'
    | 'tileSwitch'
    | 'tileSpring'
    | 'tileWater'
    | 'tileLadder'
    | 'tileSlope';
}

export const TILE_PALETTE: readonly TileSwatch[] = [
  {
    tile: 1,
    path: 'assets-cc0/kenney-match3/sprites/tiles/tile-grass.png',
    labelKey: 'tileGrass',
  },
  {
    tile: 2,
    path: 'assets-cc0/kenney-match3/sprites/tiles/tile-spikes.png',
    labelKey: 'tileSpike',
  },
  {
    tile: 3,
    path: 'assets-cc0/kenney-match3/sprites/tiles/tile-gem.png',
    labelKey: 'tileGem',
  },
  {
    tile: 5,
    path: 'assets-cc0/pixia-original/sprites/topdown-floor.png',
    labelKey: 'tileFloor',
  },
  {
    tile: 6,
    path: 'assets-cc0/pixia-original/sprites/topdown-wall.png',
    labelKey: 'tileWall',
  },
  {
    tile: 7,
    path: 'assets-cc0/pixia-original/sprites/topdown-door.png',
    labelKey: 'tileDoor',
  },
  {
    tile: 8,
    path: 'assets-cc0/pixia-original/sprites/puzzle-target.png',
    labelKey: 'tileTarget',
  },
  {
    tile: 9,
    path: 'assets-cc0/pixia-original/sprites/puzzle-switch.png',
    labelKey: 'tileSwitch',
  },
  {
    tile: 10,
    path: 'assets-cc0/pixia-original/sprites/tile-spring.png',
    labelKey: 'tileSpring',
  },
  {
    tile: 11,
    path: 'assets-cc0/pixia-original/sprites/tile-water.png',
    labelKey: 'tileWater',
  },
  {
    tile: 12,
    path: 'assets-cc0/pixia-original/sprites/tile-ladder.png',
    labelKey: 'tileLadder',
  },
  {
    tile: 13,
    path: 'assets-cc0/pixia-original/sprites/tile-slope.png',
    labelKey: 'tileSlope',
  },
  {
    tile: 14,
    path: 'assets-cc0/pixia-original/sprites/tile-slope.png',
    labelKey: 'tileSlope',
  },
];

export function tilePath(tile: number): string | undefined {
  return TILE_PALETTE.find((swatch) => swatch.tile === tile)?.path;
}

export const DEFAULT_SPRITE_SCALE = 0.25;
export const TILE_GRID = 32;
