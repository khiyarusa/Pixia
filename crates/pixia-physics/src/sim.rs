//! Deterministic fixed-step platformer simulation shared by native tests and
//! browser/export WASM (docs/01, docs/05, docs/09).
//!
//! - Fixed 60 Hz timestep; inputs are an action bitmask.
//! - Axis-separated swept AABB movement (X then Y), resolution ordered by Id.
//! - Tile collision from tile properties (ground/collision layers baked by the
//!   runtime engine); spatial hash broadphase for entity AABBs.
//! - Pooled buffers: after construction, `step` performs no heap allocation.

use pixia_ir::Id;
use serde::{Deserialize, Serialize};

use crate::{Pcg32, FIXED_DT};

pub const ACTION_LEFT: u32 = 1 << 0;
pub const ACTION_RIGHT: u32 = 1 << 1;
pub const ACTION_UP: u32 = 1 << 2;
pub const ACTION_DOWN: u32 = 1 << 3;
pub const ACTION_JUMP: u32 = 1 << 4;
pub const ACTION_RUN: u32 = 1 << 5;
pub const ACTION_DASH: u32 = 1 << 6;
pub const ALL_ACTIONS: u32 =
    ACTION_LEFT | ACTION_RIGHT | ACTION_UP | ACTION_DOWN | ACTION_JUMP | ACTION_RUN | ACTION_DASH;

pub const STATE_FLOATS_PER_ENTITY: usize = 8;
pub const DEFAULT_SEED: u64 = 0x5049_5849_4121_0001;
pub const SPATIAL_CELL_SIZE: f32 = 128.0;

/// Named collision layers (bit flags). Templates assign sensible defaults.
pub const LAYER_WORLD: u32 = 1 << 0;
pub const LAYER_PLAYER: u32 = 1 << 1;
pub const LAYER_ENEMY: u32 = 1 << 2;
pub const LAYER_PICKUP: u32 = 1 << 3;
pub const LAYER_TRIGGER: u32 = 1 << 4;

pub const TEMPLATE_MASK_PLAYER: u32 = LAYER_WORLD | LAYER_ENEMY | LAYER_PICKUP | LAYER_TRIGGER;
pub const TEMPLATE_MASK_ENEMY: u32 = LAYER_WORLD | LAYER_PLAYER | LAYER_TRIGGER;
pub const TEMPLATE_MASK_WORLD: u32 = LAYER_PLAYER | LAYER_ENEMY;
pub const TEMPLATE_MASK_PICKUP: u32 = LAYER_PLAYER;

/// Tile property flags (docs/03, docs/05).
pub const TILE_SOLID: u16 = 1 << 0;
pub const TILE_ONE_WAY: u16 = 1 << 1;
pub const TILE_HAZARD: u16 = 1 << 2;
pub const TILE_TRIGGER: u16 = 1 << 3;
/// Walkable 45-degree slope rising to the right.
pub const TILE_SLOPE_RIGHT: u16 = 1 << 4;
/// Walkable 45-degree slope rising to the left.
pub const TILE_SLOPE_LEFT: u16 = 1 << 5;
pub const TILE_LADDER: u16 = 1 << 6;
pub const TILE_ICE: u16 = 1 << 7;
/// Spring tile (stage 24): bounces dynamic platformer bodies upward.
pub const TILE_SPRING: u16 = 1 << 8;
/// Water tile (stage 24): slow fall + hold jump to swim.
pub const TILE_WATER: u16 = 1 << 9;

/// Basic palette properties: 1 grass solid, 2 spikes hazard, 3 gem trigger,
/// 4 one-way platform; unknown non-zero tiles are solid.
pub fn tile_flags(tile: u16) -> u16 {
    match tile {
        0 => 0,
        1 => TILE_SOLID,
        2 => TILE_HAZARD,
        3 => TILE_TRIGGER,
        4 => TILE_ONE_WAY,
        _ => TILE_SOLID,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimBodyKind {
    Static,
    Kinematic,
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BodyConfig {
    pub kind: SimBodyKind,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub layer: u32,
    pub mask: u32,
    pub trigger: bool,
}

impl Default for BodyConfig {
    fn default() -> Self {
        Self {
            kind: SimBodyKind::Dynamic,
            width: 32.0,
            height: 32.0,
            offset_x: 0.0,
            offset_y: 0.0,
            layer: LAYER_WORLD,
            mask: u32::MAX,
            trigger: false,
        }
    }
}

/// Top-down 8-direction motor parameters baked from IR `TopDownMotor`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TopDownConfig {
    pub move_speed: f32,
    pub acceleration: f32,
    pub friction: f32,
    pub push_strength: f32,
}

impl Default for TopDownConfig {
    fn default() -> Self {
        Self {
            move_speed: 190.0,
            acceleration: 2400.0,
            friction: 2600.0,
            push_strength: 140.0,
        }
    }
}

/// Endless-runner auto-run parameters baked from IR `RunnerMotor` (stage 21).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RunnerConfig {
    pub base_speed: f32,
    pub max_speed: f32,
    pub speed_ramp: f32,
    pub jump_power: f32,
    pub gravity: f32,
    pub slide_seconds: f32,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            base_speed: 240.0,
            max_speed: 440.0,
            speed_ramp: 4.0,
            jump_power: 640.0,
            gravity: 1900.0,
            slide_seconds: 0.55,
        }
    }
}

impl RunnerConfig {
    /// Current auto-run speed after `seconds` of running (speed ramp).
    pub fn speed_at(&self, seconds: f32) -> f32 {
        (self.base_speed + self.speed_ramp * seconds.max(0.0)).min(self.max_speed)
    }

    /// Apex height of a jump in pixels (used by chunk reachability checks).
    pub fn jump_height(&self) -> f32 {
        self.jump_power * self.jump_power / (2.0 * self.gravity)
    }

    /// Conservative horizontal jump distance at base speed (air time back to
    /// the same height), the shortest jump the runner can make.
    pub fn min_jump_distance(&self) -> f32 {
        self.base_speed * (2.0 * self.jump_power / self.gravity)
    }
}

/// Platformer feel parameters baked from the IR `PlatformerMotor` component.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotorConfig {
    pub move_speed: f32,
    pub jump_power: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub max_fall: f32,
    pub gravity: f32,
    pub fall_multiplier: f32,
    pub apex_hang: f32,
    pub apex_threshold: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub friction: f32,
    pub wall_jump_power: f32,
    pub wall_slide_speed: f32,
    pub dash_speed: f32,
    pub dash_ticks: u32,
    pub dash_cooldown: u32,
}

impl Default for MotorConfig {
    fn default() -> Self {
        Self {
            move_speed: 180.0,
            jump_power: 420.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
            max_fall: 900.0,
            gravity: 1800.0,
            fall_multiplier: 1.6,
            apex_hang: 0.5,
            apex_threshold: 60.0,
            ground_accel: 4000.0,
            air_accel: 2600.0,
            friction: 2600.0,
            wall_jump_power: 380.0,
            wall_slide_speed: 90.0,
            dash_speed: 460.0,
            dash_ticks: 10,
            dash_cooldown: 48,
        }
    }
}

/// Layer/mask matrix check: both sides must accept the other's layer.
pub fn layers_collide(a_layer: u32, a_mask: u32, b_layer: u32, b_mask: u32) -> bool {
    (a_layer & b_mask) != 0 && (b_layer & a_mask) != 0
}

/// Sparse/dense tile collision map with tile property flags.
#[derive(Debug, Clone, PartialEq)]
pub struct TileMapCollision {
    tile_size: u32,
    cols: u32,
    rows: u32,
    props: Vec<u16>,
    belts: Vec<f32>,
    springs: Vec<f32>,
}

impl TileMapCollision {
    pub fn new(width: u32, height: u32, tile_size: u32) -> Self {
        let tile_size = tile_size.max(1);
        let cols = width.div_ceil(tile_size).max(1);
        let rows = height.div_ceil(tile_size).max(1);
        Self {
            tile_size,
            cols,
            rows,
            props: vec![0; (cols * rows) as usize],
            belts: vec![0.0; (cols * rows) as usize],
            springs: vec![520.0; (cols * rows) as usize],
        }
    }

    pub fn tile_size(&self) -> u32 {
        self.tile_size
    }

    pub fn set_flags(&mut self, tile_x: u32, tile_y: u32, flags: u16) {
        if tile_x < self.cols && tile_y < self.rows {
            let index = (tile_y * self.cols + tile_x) as usize;
            self.props[index] = flags;
            self.belts[index] = 0.0;
            self.springs[index] = 520.0;
        }
    }

    /// Sets tile collision flags plus an optional conveyor surface velocity.
    pub fn set_cell(&mut self, tile_x: u32, tile_y: u32, flags: u16, conveyor: f32) {
        self.set_cell_full(tile_x, tile_y, flags, conveyor, 520.0);
    }

    /// Sets flags, conveyor speed and spring launch power for one tile.
    pub fn set_cell_full(
        &mut self,
        tile_x: u32,
        tile_y: u32,
        flags: u16,
        conveyor: f32,
        spring_power: f32,
    ) {
        if tile_x < self.cols && tile_y < self.rows {
            let index = (tile_y * self.cols + tile_x) as usize;
            self.props[index] = flags;
            self.belts[index] = if conveyor.is_finite() {
                conveyor.clamp(-500.0, 500.0)
            } else {
                0.0
            };
            self.springs[index] = if spring_power.is_finite() {
                spring_power.clamp(50.0, 2000.0)
            } else {
                520.0
            };
        }
    }

    pub fn spring_power_at(&self, tile_x: i32, tile_y: i32) -> f32 {
        if tile_x < 0 || tile_y < 0 {
            return 520.0;
        }
        let (x, y) = (tile_x as u32, tile_y as u32);
        if x >= self.cols || y >= self.rows {
            return 520.0;
        }
        self.springs[(y * self.cols + x) as usize]
    }

    pub fn belt_at(&self, tile_x: i32, tile_y: i32) -> f32 {
        if tile_x < 0 || tile_y < 0 {
            return 0.0;
        }
        let (x, y) = (tile_x as u32, tile_y as u32);
        if x >= self.cols || y >= self.rows {
            return 0.0;
        }
        self.belts[(y * self.cols + x) as usize]
    }

    /// True when any tile overlapping the rect carries `flag`.
    pub fn rect_has_flag(&self, left: f32, top: f32, right: f32, bottom: f32, flag: u16) -> bool {
        let ts = self.tile_size as f32;
        let col_start = (left / ts).floor() as i32;
        let col_end = ((right - 0.001) / ts).floor() as i32;
        let row_start = (top / ts).floor() as i32;
        let row_end = ((bottom - 0.001) / ts).floor() as i32;
        for row in row_start..=row_end {
            for col in col_start..=col_end {
                if self.flags_at(col, row) & flag != 0 {
                    return true;
                }
            }
        }
        false
    }

    /// Surface height for a walkable tile (45-degree slope or solid top)
    /// under `x` within `max_step` of the current feet height. Solid tops let
    /// a slope climb smoothly onto a raised platform without snagging on the
    /// corner tile seam; walls taller than `max_step` are ignored.
    pub fn walk_surface_at(&self, x: f32, y_bottom: f32, max_step: f32) -> Option<f32> {
        let ts = self.tile_size as f32;
        let col = (x / ts).floor() as i32;
        let base_row = (y_bottom / ts).floor() as i32;
        let mut best_slope: Option<f32> = None;
        let mut best_solid: Option<f32> = None;
        for row in (base_row - 1)..=(base_row + 1) {
            let flags = self.flags_at(col, row);
            let slope_right = flags & TILE_SLOPE_RIGHT != 0;
            let slope_left = flags & TILE_SLOPE_LEFT != 0;
            let (surface, is_slope) = if slope_right || slope_left {
                let t = (x / ts - col as f32).clamp(0.0, 1.0);
                let surface = if slope_right {
                    (row as f32 + (1.0 - t)) * ts
                } else {
                    (row as f32 + t) * ts
                };
                (surface, true)
            } else if flags & TILE_SOLID != 0 {
                (row as f32 * ts, false)
            } else {
                continue;
            };
            if (surface - y_bottom).abs() > max_step {
                continue;
            }
            let slot = if is_slope {
                &mut best_slope
            } else {
                &mut best_solid
            };
            if slot.is_none_or(|current| {
                let new_diff = (surface - y_bottom).abs();
                let old_diff = (current - y_bottom).abs();
                new_diff < old_diff || (new_diff == old_diff && surface < current)
            }) {
                *slot = Some(surface);
            }
        }
        best_slope.or(best_solid)
    }

    pub fn set_tile(&mut self, tile_x: u32, tile_y: u32, tile: u16) {
        self.set_flags(tile_x, tile_y, tile_flags(tile));
    }

    pub fn flags_at(&self, tile_x: i32, tile_y: i32) -> u16 {
        if tile_x < 0 || tile_y < 0 {
            return 0;
        }
        let (x, y) = (tile_x as u32, tile_y as u32);
        if x >= self.cols || y >= self.rows {
            return 0;
        }
        self.props[(y * self.cols + x) as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimEventKind {
    Grounded,
    LeftGround,
    Wall,
    Ceiling,
    Collision,
    TriggerEnter,
    TriggerExit,
    Hazard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimEvent {
    pub kind: SimEventKind,
    pub entity: Id,
    pub other: Id,
}

/// One simulated entity (Transform + optional Body / PlatformerMotor).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlatformConfig {
    pub base_x: f32,
    pub base_y: f32,
    pub amplitude_x: f32,
    pub amplitude_y: f32,
    pub period_ticks: u32,
    pub phase_ticks: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrumbleConfig {
    pub delay_ticks: u32,
    pub respawn_ticks: u32,
}

fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SimEntity {
    pub id: Id,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub is_player: bool,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub player_slot: u8,
    pub body: Option<BodyConfig>,
    pub motor: Option<MotorConfig>,
    pub topdown: Option<TopDownConfig>,
    pub runner: Option<RunnerConfig>,
    /// Seconds spent auto-running (drives the speed ramp).
    pub runner_clock: f32,
    /// Remaining slide time in seconds.
    pub slide_timer: f32,
    pub sliding: bool,
    /// Separate aim direction (unit vector) for top-down shooters.
    pub aim_x: f32,
    pub aim_y: f32,
    /// Deterministic tick-based platform path (stage 24).
    pub platform: Option<PlatformConfig>,
    pub crumble: Option<CrumbleConfig>,
    /// Saved body while a crumble platform is broken.
    pub platform_body: Option<BodyConfig>,
    pub platform_active: bool,
    pub crumble_timer: u32,
    /// Platform currently supporting this dynamic body (for rider carry).
    pub standing_on: Option<Id>,
    pub wall_sliding: bool,
    pub dash_timer: u32,
    pub dash_cooldown: u32,
    pub dash_dir: f32,
    pub facing: f32,
    grounded: bool,
    coyote: f32,
    jump_buffer: f32,
    jumping: bool,
}

impl SimEntity {
    pub fn new(id: Id, x: f32, y: f32, rotation: f32, scale_x: f32, scale_y: f32) -> Self {
        Self {
            id,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            rotation,
            scale_x,
            scale_y,
            is_player: false,
            player_slot: 0,
            body: None,
            motor: None,
            topdown: None,
            runner: None,
            runner_clock: 0.0,
            slide_timer: 0.0,
            sliding: false,
            aim_x: 1.0,
            aim_y: 0.0,
            platform: None,
            crumble: None,
            platform_body: None,
            platform_active: true,
            crumble_timer: 0,
            standing_on: None,
            wall_sliding: false,
            dash_timer: 0,
            dash_cooldown: 0,
            dash_dir: 1.0,
            facing: 1.0,
            grounded: false,
            coyote: 0.0,
            jump_buffer: 0.0,
            jumping: false,
        }
    }

    pub fn with_body(mut self, body: BodyConfig) -> Self {
        self.body = Some(body);
        self
    }

    pub fn with_motor(mut self, motor: MotorConfig) -> Self {
        self.motor = Some(motor);
        self
    }

    pub fn with_topdown(mut self, motor: TopDownConfig) -> Self {
        self.topdown = Some(motor);
        self
    }

    pub fn with_runner(mut self, runner: RunnerConfig) -> Self {
        self.runner = Some(runner);
        self
    }

    pub fn as_player(mut self) -> Self {
        self.is_player = true;
        self.player_slot = 0;
        self
    }

    /// Marks this entity as player 2 (second deterministic input stream, stage 46).
    pub fn as_player_slot(mut self, slot: u8) -> Self {
        self.is_player = true;
        self.player_slot = slot;
        self
    }

    pub fn is_grounded(&self) -> bool {
        self.grounded
    }

    pub fn aabb(&self) -> (f32, f32, f32, f32) {
        let b = self.body.unwrap_or_default();
        (self.x + b.offset_x, self.y + b.offset_y, b.width, b.height)
    }
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Rect {
    fn from_entity(entity: &SimEntity) -> Self {
        let b = entity.body.unwrap_or_default();
        let left = entity.x + b.offset_x;
        let top = entity.y + b.offset_y;
        Self {
            left,
            top,
            right: left + b.width,
            bottom: top + b.height,
        }
    }

    fn overlaps(&self, other: &Rect) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

#[derive(Debug, Clone)]
struct SpatialHash {
    cell_size: f32,
    cols: usize,
    rows: usize,
    buckets: Vec<Vec<usize>>,
    marks: Vec<u32>,
    epoch: u32,
}

impl SpatialHash {
    fn new(width: f32, height: f32, entity_capacity: usize) -> Self {
        let cols = ((width / SPATIAL_CELL_SIZE).ceil() as usize).max(1);
        let rows = ((height / SPATIAL_CELL_SIZE).ceil() as usize).max(1);
        let mut buckets = Vec::with_capacity(cols * rows);
        for _ in 0..cols * rows {
            // Preallocate so the tick hot loop never reallocates.
            buckets.push(Vec::with_capacity(entity_capacity.max(1)));
        }
        Self {
            cell_size: SPATIAL_CELL_SIZE,
            cols,
            rows,
            buckets,
            marks: vec![0; entity_capacity],
            epoch: 0,
        }
    }

    fn clear(&mut self) {
        for bucket in &mut self.buckets {
            bucket.clear();
        }
    }

    fn cell_x(&self, x: f32) -> usize {
        ((x / self.cell_size).floor() as i32).clamp(0, self.cols as i32 - 1) as usize
    }

    fn cell_y(&self, y: f32) -> usize {
        ((y / self.cell_size).floor() as i32).clamp(0, self.rows as i32 - 1) as usize
    }

    fn insert(&mut self, index: usize, rect: Rect) {
        let x0 = self.cell_x(rect.left);
        let x1 = self.cell_x(rect.right.max(rect.left));
        let y0 = self.cell_y(rect.top);
        let y1 = self.cell_y(rect.bottom.max(rect.top));
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                self.buckets[cy * self.cols + cx].push(index);
            }
        }
    }

    fn query(&mut self, rect: Rect, out: &mut Vec<usize>) {
        out.clear();
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.marks.fill(0);
            self.epoch = 1;
        }
        let x0 = self.cell_x(rect.left);
        let x1 = self.cell_x(rect.right.max(rect.left));
        let y0 = self.cell_y(rect.top);
        let y1 = self.cell_y(rect.bottom.max(rect.top));
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                let bucket_index = cy * self.cols + cx;
                for bucket_i in 0..self.buckets[bucket_index].len() {
                    let index = self.buckets[bucket_index][bucket_i];
                    if index < self.marks.len() && self.marks[index] != self.epoch {
                        self.marks[index] = self.epoch;
                        out.push(index);
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SweepHit {
    blocked: bool,
    other: Id,
    down: bool,
    up: bool,
}

impl SweepHit {
    const NONE: Self = Self {
        blocked: false,
        other: Id(0),
        down: false,
        up: false,
    };
}

/// Fixed-step world simulation. No allocation inside [`Simulation::step`].
#[derive(Debug, Clone)]
pub struct Simulation {
    entities: Vec<SimEntity>,
    order: Vec<usize>,
    bounds_width: f32,
    bounds_height: f32,
    tick: u64,
    input: u32,
    input_p2: u32,
    prev_jump_down: bool,
    prev_down_down: bool,
    prev_dash_down: bool,
    prev_jump_down_p2: bool,
    prev_down_down_p2: bool,
    prev_dash_down_p2: bool,
    rng: Pcg32,
    state_buffer: Vec<f32>,
    tick_hash: u32,
    tilemap: TileMapCollision,
    spatial: SpatialHash,
    candidates: Vec<usize>,
    events: Vec<SimEvent>,
    prev_triggers: Vec<(u64, u64)>,
    next_triggers: Vec<(u64, u64)>,
    topdown_world: bool,
}

/// Serializable dynamic simulation snapshot for the stage 28 save system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimSaveState {
    pub tick: u64,
    pub input: u32,
    #[serde(default)]
    pub input_p2: u32,
    pub prev_jump_down: bool,
    pub prev_down_down: bool,
    pub prev_dash_down: bool,
    #[serde(default)]
    pub prev_jump_down_p2: bool,
    #[serde(default)]
    pub prev_down_down_p2: bool,
    #[serde(default)]
    pub prev_dash_down_p2: bool,
    pub rng_state: u64,
    pub rng_inc: u64,
    pub tick_hash: u32,
    pub topdown_world: bool,
    pub prev_triggers: Vec<(u64, u64)>,
    pub next_triggers: Vec<(u64, u64)>,
    pub entities: Vec<SimEntity>,
}

impl Simulation {
    /// Requires: positive finite bounds. Ensures: pooled buffers preallocated.
    pub fn new(bounds_width: f32, bounds_height: f32, entities: Vec<SimEntity>, seed: u64) -> Self {
        let width = bounds_width.max(1.0);
        let height = bounds_height.max(1.0);
        let tilemap = TileMapCollision::new(
            width.ceil() as u32,
            height.ceil() as u32,
            pixia_ir::DEFAULT_TILE_SIZE,
        );
        Self::new_with_tiles(width, height, entities, seed, tilemap)
    }

    /// Creates a simulation backed by baked tile collision properties.
    pub fn new_with_tiles(
        bounds_width: f32,
        bounds_height: f32,
        mut entities: Vec<SimEntity>,
        seed: u64,
        tilemap: TileMapCollision,
    ) -> Self {
        let width = bounds_width.max(1.0);
        let height = bounds_height.max(1.0);
        let count = entities.len();
        let topdown_world = entities.iter().any(|entity| entity.topdown.is_some());
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|&index| entities[index].id.raw());
        let mut state_buffer = vec![0.0; count * STATE_FLOATS_PER_ENTITY];
        for (index, entity) in entities.iter().enumerate() {
            let o = index * STATE_FLOATS_PER_ENTITY;
            state_buffer[o] = entity.id.0 as f32;
            state_buffer[o + 1] = entity.x;
            state_buffer[o + 2] = entity.y;
            state_buffer[o + 3] = entity.vx;
            state_buffer[o + 4] = entity.vy;
            state_buffer[o + 5] = entity.rotation;
            state_buffer[o + 6] = entity.scale_x;
            state_buffer[o + 7] = entity.scale_y;
        }
        let mut sim = Self {
            entities: std::mem::take(&mut entities),
            order,
            bounds_width: width,
            bounds_height: height,
            tick: 0,
            input: 0,
            input_p2: 0,
            prev_jump_down: false,
            prev_down_down: false,
            prev_dash_down: false,
            prev_jump_down_p2: false,
            prev_down_down_p2: false,
            prev_dash_down_p2: false,
            rng: Pcg32::new(seed, 0x5049_5849),
            state_buffer,
            tick_hash: 0,
            tilemap,
            spatial: SpatialHash::new(width, height, count),
            candidates: Vec::with_capacity(count * 4 + 4),
            events: Vec::with_capacity(count * 4 + 8),
            prev_triggers: Vec::with_capacity(count * 4 + 4),
            next_triggers: Vec::with_capacity(count * 4 + 4),
            topdown_world,
        };
        sim.rebuild_spatial();
        sim.tick_hash = sim.compute_hash();
        sim
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    /// Captures deterministic dynamic state for save slots (stage 28).
    pub fn save_state(&self) -> SimSaveState {
        SimSaveState {
            tick: self.tick,
            input: self.input,
            input_p2: self.input_p2,
            prev_jump_down: self.prev_jump_down,
            prev_down_down: self.prev_down_down,
            prev_dash_down: self.prev_dash_down,
            prev_jump_down_p2: self.prev_jump_down_p2,
            prev_down_down_p2: self.prev_down_down_p2,
            prev_dash_down_p2: self.prev_dash_down_p2,
            rng_state: self.rng.state(),
            rng_inc: self.rng.inc(),
            tick_hash: self.tick_hash,
            topdown_world: self.topdown_world,
            prev_triggers: self.prev_triggers.clone(),
            next_triggers: self.next_triggers.clone(),
            entities: self.entities.clone(),
        }
    }

    /// Restores a saved dynamic state; requires the same entity layout.
    pub fn restore_state(&mut self, state: &SimSaveState) -> bool {
        if state.entities.len() != self.entities.len() {
            return false;
        }
        if self
            .entities
            .iter()
            .zip(state.entities.iter())
            .any(|(current, saved)| current.id != saved.id)
        {
            return false;
        }
        self.entities = state.entities.clone();
        self.tick = state.tick;
        self.input = state.input;
        self.input_p2 = state.input_p2;
        self.prev_jump_down = state.prev_jump_down;
        self.prev_down_down = state.prev_down_down;
        self.prev_dash_down = state.prev_dash_down;
        self.prev_jump_down_p2 = state.prev_jump_down_p2;
        self.prev_down_down_p2 = state.prev_down_down_p2;
        self.prev_dash_down_p2 = state.prev_dash_down_p2;
        self.rng = Pcg32::from_parts(state.rng_state, state.rng_inc);
        self.tick_hash = state.tick_hash;
        self.topdown_world = state.topdown_world;
        self.prev_triggers = state.prev_triggers.clone();
        self.next_triggers = state.next_triggers.clone();
        self.events.clear();
        self.candidates.clear();
        self.write_state_buffer();
        self.rebuild_spatial();
        true
    }

    pub fn tick_hash(&self) -> u32 {
        self.tick_hash
    }

    pub fn input(&self) -> u32 {
        self.input
    }

    pub fn entities(&self) -> &[SimEntity] {
        &self.entities
    }

    pub fn events(&self) -> &[SimEvent] {
        &self.events
    }

    pub fn tilemap(&self) -> &TileMapCollision {
        &self.tilemap
    }

    pub fn rng(&self) -> Pcg32 {
        self.rng
    }

    pub fn state_floats(&self) -> &[f32] {
        &self.state_buffer
    }

    /// Sets the action bitmask used by subsequent ticks (unknown bits masked).
    pub fn set_input(&mut self, mask: u32) {
        self.input = mask & ALL_ACTIONS;
    }

    /// Sets the player-2 action bitmask (stage 46 second deterministic stream).
    pub fn set_input_p2(&mut self, mask: u32) {
        self.input_p2 = mask & ALL_ACTIONS;
    }

    pub fn input_p2(&self) -> u32 {
        self.input_p2
    }

    /// Behaviour action: expose an entity's transform x/y and body size.
    pub fn entity_bounds(&self, id: Id) -> Option<(f32, f32, f32, f32)> {
        self.entities
            .iter()
            .find(|entity| entity.id == id)
            .map(|entity| {
                let body = entity.body.unwrap_or_default();
                (
                    entity.x + body.offset_x,
                    entity.y + body.offset_y,
                    body.width,
                    body.height,
                )
            })
    }

    /// Effective world bounds including the half-height slide box (stage 21).
    pub fn effective_bounds(&self, id: Id) -> Option<(f32, f32, f32, f32)> {
        self.entities
            .iter()
            .find(|entity| entity.id == id)
            .map(|entity| {
                let body = entity.body.unwrap_or_default();
                if entity.sliding {
                    let slide_h = (body.height * 0.5).max(1.0);
                    (
                        entity.x + body.offset_x,
                        entity.y + body.offset_y + (body.height - slide_h),
                        body.width,
                        slide_h,
                    )
                } else {
                    (
                        entity.x + body.offset_x,
                        entity.y + body.offset_y,
                        body.width,
                        body.height,
                    )
                }
            })
    }

    /// Sets an entity's visual scale (pooled runner segments/obstacles, stage 26 juice).
    pub fn set_entity_scale(&mut self, id: Id, scale_x: f32, scale_y: f32) {
        if !scale_x.is_finite() || !scale_y.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.scale_x = scale_x;
            entity.scale_y = scale_y;
            self.write_state_buffer();
        }
    }

    /// Behaviour action: set horizontal velocity directly (patrol enemies).
    pub fn set_velocity_x(&mut self, id: Id, vx: f32) {
        if !vx.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.vx = vx;
        }
    }

    /// True when world point (x, y) lies inside a solid tile.
    pub fn is_solid_at(&self, x: f32, y: f32) -> bool {
        let tile_size = self.tilemap.tile_size() as f32;
        let tx = (x / tile_size).floor() as i32;
        let ty = (y / tile_size).floor() as i32;
        self.tilemap.flags_at(tx, ty) & TILE_SOLID != 0
    }

    /// Hides a collected/destroyed entity by moving it off-world and removing
    /// its collision body (state buffer still keeps its slot for renderer indexes).
    pub fn hide_entity(&mut self, id: Id) {
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.x = -10000.0;
            entity.y = -10000.0;
            entity.vx = 0.0;
            entity.vy = 0.0;
            entity.body = None;
            entity.motor = None;
            entity.grounded = false;
            entity.sliding = false;
            entity.slide_timer = 0.0;
        }
    }

    /// Stage 18 tween helper: place an entity at an exact world position.
    pub fn set_entity_position(&mut self, id: Id, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.x = x;
            entity.y = y;
            entity.vx = 0.0;
            entity.vy = 0.0;
            entity.grounded = false;
        }
    }

    /// Stage 18 spawn helper: restore an entity (body/motor + position) even
    /// after it was hidden/collected.
    pub fn respawn_entity(
        &mut self,
        id: Id,
        x: f32,
        y: f32,
        body: Option<BodyConfig>,
        motor: Option<MotorConfig>,
    ) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.x = x;
            entity.y = y;
            entity.vx = 0.0;
            entity.vy = 0.0;
            entity.body = body;
            entity.motor = motor;
            entity.grounded = false;
        }
    }

    /// Behaviour action: change an entity's run speed (platformer or top-down).
    pub fn set_motor_speed(&mut self, id: Id, speed: f32) {
        if !speed.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            if let Some(motor) = &mut entity.motor {
                motor.move_speed = speed.max(0.0);
            }
            if let Some(topdown) = &mut entity.topdown {
                topdown.move_speed = speed.max(0.0);
            }
        }
    }

    /// Current visual transform scale of an entity.
    pub fn entity_scale(&self, id: Id) -> Option<(f32, f32)> {
        self.entities
            .iter()
            .find(|entity| entity.id == id)
            .map(|entity| (entity.scale_x, entity.scale_y))
    }

    /// Behaviour action: set both velocity components (top-down chase/shoot).
    pub fn set_velocity_xy(&mut self, id: Id, vx: f32, vy: f32) {
        if !vx.is_finite() || !vy.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            entity.vx = vx;
            entity.vy = vy;
        }
    }

    /// Current aim unit vector of an entity (top-down shooters, stage 20).
    pub fn aim_of(&self, id: Id) -> Option<(f32, f32)> {
        self.entities
            .iter()
            .find(|entity| entity.id == id)
            .map(|entity| (entity.aim_x, entity.aim_y))
    }

    pub fn is_top_down(&self) -> bool {
        self.topdown_world
    }

    fn push_if_dynamic(&mut self, id: Id, dx: f32, dy: f32) {
        if id.is_zero() || (dx == 0.0 && dy == 0.0) {
            return;
        }
        let Some(index) = self.entities.iter().position(|entity| entity.id == id) else {
            return;
        };
        let entity = self.entities[index];
        if entity.motor.is_some() || entity.topdown.is_some() {
            return;
        }
        let Some(body) = entity.body else {
            return;
        };
        if body.kind != SimBodyKind::Dynamic || body.trigger {
            return;
        }
        let mut x = entity.x;
        let mut y = entity.y;
        let mut moved = false;
        if dx != 0.0 {
            let hit = self.sweep_x(index, body, &mut x, y, dx);
            if !hit.blocked && hit.other.is_zero() {
                moved = true;
            }
        }
        if dy != 0.0 {
            let hit = self.sweep_y(index, body, x, &mut y, dy);
            if !hit.blocked && hit.other.is_zero() {
                moved = true;
            }
        }
        if moved {
            self.entities[index].x = x;
            self.entities[index].y = y;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_topdown(
        &mut self,
        index: usize,
        entity: SimEntity,
        body: BodyConfig,
        topdown: Option<TopDownConfig>,
        axis_x: f32,
        axis_y: f32,
        speed_scale: f32,
    ) {
        let mut x = entity.x;
        let mut y = entity.y;
        let mut vx = entity.vx;
        let mut vy = entity.vy;
        let mut aim_x = entity.aim_x;
        let mut aim_y = entity.aim_y;
        let mut push_dx = 0.0_f32;
        let mut push_dy = 0.0_f32;
        let mut push_strength = 0.0_f32;
        if let Some(td) = topdown {
            if entity.is_player {
                if axis_x != 0.0 || axis_y != 0.0 {
                    let len = (axis_x * axis_x + axis_y * axis_y).sqrt();
                    let nx = axis_x / len;
                    let ny = axis_y / len;
                    let target_x = nx * td.move_speed * speed_scale;
                    let target_y = ny * td.move_speed * speed_scale;
                    vx = move_towards(vx, target_x, td.acceleration * FIXED_DT);
                    vy = move_towards(vy, target_y, td.acceleration * FIXED_DT);
                    aim_x = nx;
                    aim_y = ny;
                } else {
                    vx = move_towards(vx, 0.0, td.friction * FIXED_DT);
                    vy = move_towards(vy, 0.0, td.friction * FIXED_DT);
                }
                push_strength = td.push_strength;
            } else if vx != 0.0 || vy != 0.0 {
                let len = (vx * vx + vy * vy).sqrt();
                if len > 1e-6 {
                    aim_x = vx / len;
                    aim_y = vy / len;
                }
            }
        }
        let dx = vx * FIXED_DT;
        let dy = vy * FIXED_DT;
        if push_strength > 0.0 && dx != 0.0 {
            push_dx = dx.signum() * dx.abs().min(push_strength * FIXED_DT);
        }
        if push_strength > 0.0 && dy != 0.0 {
            push_dy = dy.signum() * dy.abs().min(push_strength * FIXED_DT);
        }
        let hit_x = self.sweep_x(index, body, &mut x, y, dx);
        if hit_x.blocked {
            if push_dx != 0.0 {
                self.push_if_dynamic(hit_x.other, push_dx, 0.0);
            }
            vx = 0.0;
        }
        let hit_y = self.sweep_y(index, body, x, &mut y, dy);
        if hit_y.blocked {
            if push_dy != 0.0 {
                self.push_if_dynamic(hit_y.other, 0.0, push_dy);
            }
            vy = 0.0;
        }
        if hit_x.blocked {
            self.events.push(SimEvent {
                kind: if hit_x.other.0 == 0 {
                    SimEventKind::Wall
                } else {
                    SimEventKind::Collision
                },
                entity: entity.id,
                other: hit_x.other,
            });
        }
        if hit_y.blocked {
            self.events.push(SimEvent {
                kind: if hit_y.other.0 == 0 {
                    SimEventKind::Wall
                } else {
                    SimEventKind::Collision
                },
                entity: entity.id,
                other: hit_y.other,
            });
        }
        let updated = &mut self.entities[index];
        updated.x = x;
        updated.y = y;
        updated.vx = vx;
        updated.vy = vy;
        updated.aim_x = aim_x;
        updated.aim_y = aim_y;
    }

    /// Behaviour action: launch an entity upward with a fixed jump velocity.
    pub fn apply_jump(&mut self, id: Id, power: f32) {
        if !power.is_finite() {
            return;
        }
        if let Some(entity) = self.entities.iter_mut().find(|entity| entity.id == id) {
            if entity.body.is_some() {
                entity.vy = -power.max(0.0);
                entity.grounded = false;
                entity.jumping = true;
            }
        }
    }

    /// Deterministic tick-based platform path sample (0 at base, 1 at full
    /// amplitude, then back to 0 — triangle wave).
    fn platform_sample(&self, cfg: &PlatformConfig) -> (f32, f32) {
        let period = u64::from(cfg.period_ticks.max(2));
        let half = period as f32 * 0.5;
        let phase = ((self.tick + u64::from(cfg.phase_ticks)) % period) as f32;
        let t = if phase < half {
            phase / half
        } else {
            2.0 - phase / half
        }
        .clamp(0.0, 1.0);
        (
            cfg.base_x + cfg.amplitude_x * t,
            cfg.base_y + cfg.amplitude_y * t,
        )
    }

    fn rect_overlaps_solid(&self, left: f32, top: f32, width: f32, height: f32) -> bool {
        self.tilemap
            .rect_has_flag(left, top, left + width, top + height, TILE_SOLID)
    }

    /// Moves deterministic platforms, carries standing riders (with crush
    /// push-out/detach, never stuck/jitter) and drives crumbling platforms
    /// with deterministic respawn (stage 24).
    fn update_platforms(&mut self) {
        let count = self.entities.len();
        for index in 0..count {
            let entity = self.entities[index];
            let Some(cfg) = entity.platform else {
                continue;
            };
            if entity.crumble.is_some() && !entity.platform_active {
                let timer = entity.crumble_timer.saturating_sub(1);
                if timer == 0 {
                    let (nx, ny) = self.platform_sample(&cfg);
                    let body = entity.platform_body.or(entity.body);
                    let e = &mut self.entities[index];
                    e.platform_active = true;
                    e.platform_body = None;
                    e.body = body;
                    e.x = nx;
                    e.y = ny;
                    e.vx = 0.0;
                    e.vy = 0.0;
                    e.crumble_timer = 0;
                } else {
                    self.entities[index].crumble_timer = timer;
                }
                continue;
            }
            let (nx, ny) = self.platform_sample(&cfg);
            let dx = nx - entity.x;
            let dy = ny - entity.y;
            self.entities[index].x = nx;
            self.entities[index].y = ny;
            let id = entity.id;
            if let Some(crumble) = entity.crumble {
                let has_rider = self.entities.iter().any(|rider| {
                    rider.id != id
                        && rider.standing_on == Some(id)
                        && rider
                            .body
                            .is_some_and(|body| body.kind == SimBodyKind::Dynamic)
                });
                let mut timer = self.entities[index].crumble_timer;
                if timer == 0 && has_rider {
                    timer = crumble.delay_ticks.max(1);
                }
                if timer > 0 {
                    timer -= 1;
                    if timer == 0 {
                        let body = self.entities[index].body.take();
                        let e = &mut self.entities[index];
                        e.platform_body = body;
                        e.platform_active = false;
                        e.x = -10000.0;
                        e.y = -10000.0;
                        e.crumble_timer = crumble.respawn_ticks.max(1);
                        for rider in &mut self.entities {
                            if rider.standing_on == Some(id) {
                                rider.standing_on = None;
                                rider.grounded = false;
                            }
                        }
                        continue;
                    }
                }
                self.entities[index].crumble_timer = timer;
            }
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            for rider_index in 0..self.entities.len() {
                if rider_index == index {
                    continue;
                }
                let old_px = entity.x;
                let old_py = entity.y;
                let old_pw = entity.body.map_or(0.0, |body| body.width);
                let old_ph = entity.body.map_or(0.0, |body| body.height);
                let old_po = entity
                    .body
                    .map_or((0.0, 0.0), |body| (body.offset_x, body.offset_y));
                let rider = self.entities[rider_index];
                let resting_on_top = rider
                    .body
                    .is_some_and(|body| body.kind == SimBodyKind::Dynamic)
                    && rider.standing_on.is_none()
                    && {
                        let rb = rider.body.unwrap_or_default();
                        let left = rider.x + rb.offset_x;
                        let right = left + rb.width;
                        let bottom = rider.y + rb.offset_y + rb.height;
                        right > old_px + old_po.0 + 0.5
                            && left < old_px + old_po.0 + old_pw - 0.5
                            && (bottom - (old_py + old_po.1)).abs() <= 2.0
                            && old_pw > 0.0
                            && old_ph > 0.0
                    };
                if rider.standing_on != Some(id) && !resting_on_top {
                    continue;
                }
                if resting_on_top {
                    self.entities[rider_index].standing_on = Some(id);
                }
                let Some(body) = rider.body else {
                    continue;
                };
                if body.kind != SimBodyKind::Dynamic {
                    continue;
                }
                let old_x = rider.x;
                let old_y = rider.y;
                let mut new_x = old_x + dx;
                let mut new_y = old_y + dy;
                let both_ok = !self.rect_overlaps_solid(
                    new_x + body.offset_x,
                    new_y + body.offset_y,
                    body.width,
                    body.height,
                );
                let x_only_ok = !self.rect_overlaps_solid(
                    new_x + body.offset_x,
                    old_y + body.offset_y,
                    body.width,
                    body.height,
                );
                let y_only_ok = !self.rect_overlaps_solid(
                    old_x + body.offset_x,
                    new_y + body.offset_y,
                    body.width,
                    body.height,
                );
                let mut blocked = false;
                if !both_ok {
                    if x_only_ok {
                        new_y = old_y;
                        blocked = true;
                    } else if y_only_ok {
                        new_x = old_x;
                        blocked = true;
                    } else {
                        new_x = old_x;
                        new_y = old_y;
                        blocked = true;
                    }
                }
                new_x = new_x.clamp(
                    0.0,
                    (self.bounds_width - body.offset_x - body.width).max(0.0),
                );
                new_y = new_y.clamp(
                    0.0,
                    (self.bounds_height - body.offset_y - body.height).max(0.0),
                );
                let still_ok = !self.rect_overlaps_solid(
                    new_x + body.offset_x,
                    new_y + body.offset_y,
                    body.width,
                    body.height,
                );
                let r = &mut self.entities[rider_index];
                if still_ok {
                    r.x = new_x;
                    r.y = new_y;
                }
                if blocked || !still_ok {
                    r.standing_on = None;
                    self.events.push(SimEvent {
                        kind: SimEventKind::Collision,
                        entity: rider.id,
                        other: id,
                    });
                }
            }
        }
    }

    /// Advances exactly one fixed 60 Hz tick.
    ///
    /// Requires: state buffers were preallocated in `new`.
    /// Ensures: deterministic hash; solid bodies never tunnel through tiles.
    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        let _noise = self.rng.next_u32();
        self.events.clear();
        let p1_jump_down = self.input & ACTION_JUMP != 0;
        let p1_jump_pressed = p1_jump_down && !self.prev_jump_down;
        self.prev_jump_down = p1_jump_down;
        let p1_down_down = self.input & ACTION_DOWN != 0;
        let p1_down_pressed = p1_down_down && !self.prev_down_down;
        self.prev_down_down = p1_down_down;
        let p1_dash_down = self.input & ACTION_DASH != 0;
        let p1_dash_pressed = p1_dash_down && !self.prev_dash_down;
        self.prev_dash_down = p1_dash_down;
        let p2_jump_down = self.input_p2 & ACTION_JUMP != 0;
        let p2_jump_pressed = p2_jump_down && !self.prev_jump_down_p2;
        self.prev_jump_down_p2 = p2_jump_down;
        let p2_down_down = self.input_p2 & ACTION_DOWN != 0;
        let p2_down_pressed = p2_down_down && !self.prev_down_down_p2;
        self.prev_down_down_p2 = p2_down_down;
        let p2_dash_down = self.input_p2 & ACTION_DASH != 0;
        let p2_dash_pressed = p2_dash_down && !self.prev_dash_down_p2;
        self.prev_dash_down_p2 = p2_dash_down;

        self.update_platforms();
        self.rebuild_spatial();

        for order_index in 0..self.order.len() {
            let index = self.order[order_index];
            let entity = self.entities[index];
            let Some(body) = entity.body else {
                continue;
            };
            if body.kind != SimBodyKind::Dynamic {
                continue;
            }
            let ent_input = if entity.player_slot == 1 {
                self.input_p2
            } else {
                self.input
            };
            let (jump_down, jump_pressed, _down_down, down_pressed, _dash_down, dash_pressed) =
                if entity.player_slot == 1 {
                    (
                        p2_jump_down,
                        p2_jump_pressed,
                        p2_down_down,
                        p2_down_pressed,
                        p2_dash_down,
                        p2_dash_pressed,
                    )
                } else {
                    (
                        p1_jump_down,
                        p1_jump_pressed,
                        p1_down_down,
                        p1_down_pressed,
                        p1_dash_down,
                        p1_dash_pressed,
                    )
                };
            let axis = {
                let mut value = 0.0_f32;
                if ent_input & ACTION_LEFT != 0 {
                    value -= 1.0;
                }
                if ent_input & ACTION_RIGHT != 0 {
                    value += 1.0;
                }
                value
            };
            let axis_y = {
                let mut value = 0.0_f32;
                if ent_input & ACTION_UP != 0 {
                    value -= 1.0;
                }
                if ent_input & ACTION_DOWN != 0 {
                    value += 1.0;
                }
                value
            };
            let speed_scale = if ent_input & ACTION_RUN != 0 {
                1.5_f32
            } else {
                1.0_f32
            };
            let runner = entity.runner;
            let mut runner_clock = entity.runner_clock;
            let mut slide_timer = entity.slide_timer;
            let mut sliding = entity.sliding;
            if let Some(rc) = runner {
                if entity.is_player {
                    runner_clock += FIXED_DT;
                    if down_pressed && !sliding && slide_timer <= 0.0 {
                        sliding = true;
                        slide_timer = rc.slide_seconds;
                    }
                    if sliding {
                        slide_timer = (slide_timer - FIXED_DT).max(0.0);
                        if slide_timer <= 0.0 {
                            sliding = false;
                        }
                    }
                }
            }
            // Sliding halves the collision height while keeping the feet fixed.
            let body = if sliding {
                let slide_h = (body.height * 0.5).max(1.0);
                BodyConfig {
                    height: slide_h,
                    offset_y: body.offset_y + (body.height - slide_h),
                    ..body
                }
            } else {
                body
            };
            if entity.topdown.is_some() {
                self.step_topdown(
                    index,
                    entity,
                    body,
                    entity.topdown,
                    axis,
                    axis_y,
                    speed_scale,
                );
                continue;
            }
            if self.topdown_world && entity.motor.is_none() {
                if entity.vx != 0.0 || entity.vy != 0.0 {
                    self.step_topdown(index, entity, body, None, 0.0, 0.0, 1.0);
                }
                continue;
            }
            let mut x = entity.x;
            let mut y = entity.y;
            let mut vx = entity.vx;
            let mut vy = entity.vy;
            let grounded_before = entity.grounded;
            let mut grounded = grounded_before;
            let mut coyote = entity.coyote;
            let mut buffer = entity.jump_buffer;
            let mut jumping = entity.jumping;
            let mut wall_sliding = false;
            let mut dash_timer = entity.dash_timer;
            let mut dash_cooldown = entity.dash_cooldown.saturating_sub(1);
            let mut dash_dir = entity.dash_dir;
            let mut facing = entity.facing;
            let classic = runner.is_none();
            let ts = self.tilemap.tile_size() as f32;
            let feet_x = x + body.offset_x + body.width / 2.0;
            let feet_y = y + body.offset_y + body.height + 1.0;
            let foot_tx = (feet_x / ts).floor() as i32;
            let foot_ty = (feet_y / ts).floor() as i32;
            let foot_flags = self.tilemap.flags_at(foot_tx, foot_ty);
            let foot_belt = self.tilemap.belt_at(foot_tx, foot_ty);
            let body_left = x + body.offset_x;
            let body_top = y + body.offset_y;
            let body_right = body_left + body.width;
            let body_bottom = body_top + body.height;
            let on_ladder = self.tilemap.rect_has_flag(
                body_left,
                body_top,
                body_right,
                body_bottom,
                TILE_LADDER,
            );
            let in_water = self.tilemap.rect_has_flag(
                body_left,
                body_top,
                body_right,
                body_bottom,
                TILE_WATER,
            );
            let wall_left = body_left <= 0.001
                || self.tilemap.rect_has_flag(
                    body_left - 2.0,
                    body_top + 1.0,
                    body_left,
                    body_bottom - 1.0,
                    TILE_SOLID,
                );
            let wall_right = body_right >= self.bounds_width - 0.001
                || self.tilemap.rect_has_flag(
                    body_right,
                    body_top + 1.0,
                    body_right + 2.0,
                    body_bottom - 1.0,
                    TILE_SOLID,
                );

            if let Some(motor) = entity.motor {
                let ice = grounded && foot_flags & TILE_ICE != 0;
                let friction_scale = if ice { 0.18 } else { 1.0 };
                let accel_scale = if ice { 0.45 } else { 1.0 };
                let mut gravity = motor.gravity;
                let mut wall_jumped = false;
                if classic {
                    if axis != 0.0 {
                        facing = axis;
                    }
                    if entity.is_player && dash_pressed && dash_cooldown == 0 && dash_timer == 0 {
                        dash_timer = motor.dash_ticks.max(1);
                        dash_dir = if axis != 0.0 {
                            axis
                        } else if facing.abs() > 0.5 {
                            facing
                        } else {
                            1.0
                        };
                        dash_cooldown = motor.dash_cooldown;
                        vy = 0.0;
                    }
                    if !grounded && (wall_left || wall_right) {
                        let pressing_wall = (axis < 0.0 && wall_left) || (axis > 0.0 && wall_right);
                        if pressing_wall {
                            wall_sliding = true;
                            if vy > motor.wall_slide_speed {
                                vy = motor.wall_slide_speed;
                            }
                        }
                        if entity.is_player && jump_pressed {
                            let away = if wall_left { 1.0 } else { -1.0 };
                            vy = -motor.wall_jump_power;
                            vx = away * motor.move_speed * 1.1;
                            grounded = false;
                            coyote = 0.0;
                            buffer = 0.0;
                            jumping = true;
                            wall_jumped = true;
                            wall_sliding = false;
                            dash_timer = 0;
                        }
                    }
                }
                if let Some(rc) = runner {
                    if entity.is_player {
                        let target = rc.speed_at(runner_clock);
                        vx = move_towards(vx, target, 3200.0 * FIXED_DT);
                        if grounded {
                            coyote = 0.1;
                        } else {
                            coyote = (coyote - FIXED_DT).max(0.0);
                        }
                        if jump_pressed {
                            buffer = motor.jump_buffer;
                        } else {
                            buffer = (buffer - FIXED_DT).max(0.0);
                        }
                        if buffer > 0.0 && (grounded || coyote > 0.0) {
                            vy = -rc.jump_power;
                            grounded = false;
                            coyote = 0.0;
                            buffer = 0.0;
                            jumping = true;
                            sliding = false;
                            slide_timer = 0.0;
                        }
                        gravity = rc.gravity;
                    } else {
                        vx = move_towards(vx, 0.0, motor.friction * FIXED_DT);
                    }
                } else if entity.is_player {
                    if dash_timer > 0 {
                        vx = dash_dir * motor.dash_speed;
                        vy = 0.0;
                        gravity = 0.0;
                    } else {
                        let belt = if grounded { foot_belt } else { 0.0 };
                        let target = axis * motor.move_speed * speed_scale + belt;
                        if axis != 0.0 || belt != 0.0 {
                            let accel = if grounded {
                                motor.ground_accel
                            } else {
                                motor.air_accel
                            };
                            vx = move_towards(vx, target, accel * accel_scale * FIXED_DT);
                        } else {
                            let decel = if grounded {
                                motor.friction * friction_scale
                            } else {
                                motor.air_accel * 0.2
                            };
                            vx = move_towards(vx, 0.0, decel * FIXED_DT);
                        }
                        if grounded {
                            coyote = motor.coyote_time;
                        } else {
                            coyote = (coyote - FIXED_DT).max(0.0);
                        }
                        if jump_pressed && !wall_jumped {
                            buffer = motor.jump_buffer;
                        } else {
                            buffer = (buffer - FIXED_DT).max(0.0);
                        }
                        if buffer > 0.0 && (grounded || coyote > 0.0) && !wall_jumped {
                            vy = -motor.jump_power;
                            grounded = false;
                            coyote = 0.0;
                            buffer = 0.0;
                            jumping = true;
                        }
                    }
                } else {
                    vx = move_towards(vx, 0.0, motor.friction * FIXED_DT);
                }
                if dash_timer > 0 {
                    vy = 0.0;
                } else {
                    if vy > 0.0 {
                        gravity *= motor.fall_multiplier;
                    }
                    if vy.abs() <= motor.apex_threshold {
                        gravity *= motor.apex_hang;
                    }
                    if jumping && !jump_down && vy < 0.0 {
                        gravity *= 2.4;
                    }
                    if in_water && classic {
                        gravity *= 0.32;
                    }
                    let max_fall = if in_water && classic {
                        motor.max_fall.min(160.0)
                    } else {
                        motor.max_fall
                    };
                    vy = (vy + gravity * FIXED_DT).min(max_fall);
                    if wall_sliding && vy > motor.wall_slide_speed {
                        vy = motor.wall_slide_speed;
                    }
                    if in_water && classic && entity.is_player && jump_down {
                        vy = (vy - 950.0 * FIXED_DT).max(-150.0);
                    }
                }
            } else {
                let gravity = if vy > 0.0 { 1800.0 * 1.6 } else { 1800.0 };
                vy = (vy + gravity * FIXED_DT).min(900.0);
            }

            if on_ladder && entity.motor.is_some() {
                if entity.is_player && ent_input & ACTION_UP != 0 {
                    vy = -150.0;
                } else if entity.is_player && ent_input & ACTION_DOWN != 0 {
                    vy = 150.0;
                } else if vy > 90.0 {
                    vy = 90.0;
                }
                if vy < 0.0 {
                    jumping = false;
                    grounded = false;
                }
            }

            // Slopes: idle players slide gently downhill (stage 24).
            if classic && grounded && axis == 0.0 && entity.motor.is_some() && dash_timer == 0 {
                let fx = ((x + body.offset_x + body.width / 2.0) / ts).floor() as i32;
                let fy = ((y + body.offset_y + body.height + 0.5) / ts).floor() as i32;
                let flags = self.tilemap.flags_at(fx, fy);
                let slide_dir = if flags & TILE_SLOPE_RIGHT != 0 {
                    -1.0
                } else if flags & TILE_SLOPE_LEFT != 0 {
                    1.0
                } else {
                    0.0
                };
                if slide_dir != 0.0 {
                    if let Some(motor) = entity.motor {
                        vx = move_towards(
                            vx,
                            slide_dir * motor.move_speed * 0.45,
                            motor.ground_accel * 0.35 * FIXED_DT,
                        );
                    }
                }
            }

            let dx = vx * FIXED_DT;
            if grounded {
                let edge_x = if dx > 0.0 {
                    x + body.offset_x + body.width - 0.01 + dx
                } else if dx < 0.0 {
                    x + body.offset_x + 0.01 + dx
                } else {
                    x + body.offset_x + body.width / 2.0
                };
                let lead_x = edge_x;
                let feet = y + body.offset_y + body.height;
                if let Some(surface) = self.tilemap.walk_surface_at(lead_x, feet, ts * 1.05) {
                    let desired = surface - body.offset_y - body.height;
                    if (desired - y).abs() <= ts * 1.05 {
                        y = desired;
                        if vy > 0.0 {
                            vy = 0.0;
                        }
                        grounded = true;
                    }
                }
            }
            let hit_x = self.sweep_x(index, body, &mut x, y, dx);
            if hit_x.blocked {
                vx = 0.0;
                if dash_timer > 0 {
                    dash_timer = 0;
                }
            }
            let dy = vy * FIXED_DT;
            let hit_y = self.sweep_y(index, body, x, &mut y, dy);
            if hit_y.down {
                vy = 0.0;
                grounded = true;
                jumping = false;
                if classic {
                    let fx = ((x + body.offset_x + body.width / 2.0) / ts).floor() as i32;
                    let fy = ((y + body.offset_y + body.height + 1.0) / ts).floor() as i32;
                    if self.tilemap.flags_at(fx, fy) & TILE_SPRING != 0 {
                        vy = -self.tilemap.spring_power_at(fx, fy);
                        grounded = false;
                        jumping = false;
                    }
                }
            } else if hit_y.up {
                vy = 0.0;
                grounded = false;
            } else if dy > 0.0 {
                grounded = false;
            }
            dash_timer = dash_timer.saturating_sub(1);
            let standing_on = if grounded && hit_y.down && hit_y.other.0 != 0 {
                Some(hit_y.other)
            } else {
                None
            };
            if hit_x.blocked {
                let kind = if hit_x.other.0 == 0 {
                    SimEventKind::Wall
                } else {
                    SimEventKind::Collision
                };
                self.events.push(SimEvent {
                    kind,
                    entity: entity.id,
                    other: hit_x.other,
                });
            }
            if hit_y.other.0 != 0 && (hit_y.down || hit_y.up) {
                self.events.push(SimEvent {
                    kind: SimEventKind::Collision,
                    entity: entity.id,
                    other: hit_y.other,
                });
            }
            if hit_y.up {
                self.events.push(SimEvent {
                    kind: SimEventKind::Ceiling,
                    entity: entity.id,
                    other: Id(0),
                });
            }

            let updated = &mut self.entities[index];
            updated.x = x;
            updated.y = y;
            updated.vx = vx;
            updated.vy = vy;
            updated.grounded = grounded;
            updated.coyote = coyote;
            updated.jump_buffer = buffer;
            updated.jumping = jumping;
            updated.runner_clock = runner_clock;
            updated.slide_timer = slide_timer;
            updated.sliding = sliding;
            updated.wall_sliding = wall_sliding;
            updated.dash_timer = dash_timer;
            updated.dash_cooldown = dash_cooldown;
            updated.dash_dir = dash_dir;
            updated.facing = facing;
            updated.standing_on = standing_on;

            if !grounded_before && grounded {
                self.events.push(SimEvent {
                    kind: SimEventKind::Grounded,
                    entity: entity.id,
                    other: Id(0),
                });
            } else if grounded_before && !grounded {
                self.events.push(SimEvent {
                    kind: SimEventKind::LeftGround,
                    entity: entity.id,
                    other: Id(0),
                });
            }
        }

        self.update_triggers_and_hazards();
        self.write_state_buffer();
        self.tick_hash = self.compute_hash();
    }

    fn rebuild_spatial(&mut self) {
        self.spatial.clear();
        for index in 0..self.entities.len() {
            if self.entities[index].body.is_some() {
                let rect = Rect::from_entity(&self.entities[index]);
                self.spatial.insert(index, rect);
            }
        }
    }

    fn sweep_x(
        &mut self,
        index: usize,
        body: BodyConfig,
        x: &mut f32,
        y: f32,
        dx: f32,
    ) -> SweepHit {
        if dx == 0.0 {
            return SweepHit::NONE;
        }
        let tile_size = self.tilemap.tile_size() as f32;
        let left = *x + body.offset_x;
        let top = y + body.offset_y;
        let right = left + body.width;
        let bottom = top + body.height;
        let min_x = -body.offset_x;
        let max_x = self.bounds_width - body.offset_x - body.width;
        let mut allowed = dx.abs();
        let sign = if dx > 0.0 { 1.0 } else { -1.0 };
        let mut other = Id(0);

        let row_start = ((top + 0.001) / tile_size).floor() as i32;
        let row_end = ((bottom - 0.001) / tile_size).floor() as i32;
        if dx > 0.0 {
            let new_right = right + dx;
            let col_start = ((right - 0.001) / tile_size).floor() as i32;
            let col_end = (new_right / tile_size).floor() as i32;
            for col in col_start..=col_end {
                for row in row_start..=row_end {
                    let flags = self.tilemap.flags_at(col, row);
                    if flags & TILE_SOLID == 0 {
                        continue;
                    }
                    let boundary = col as f32 * tile_size;
                    if boundary >= right - 0.001 && boundary <= new_right + 0.001 {
                        let candidate = (boundary - right).max(0.0);
                        if candidate < allowed {
                            allowed = candidate;
                        }
                    }
                }
            }
            if max_x < *x + allowed {
                let candidate = (max_x - *x).max(0.0);
                if candidate < allowed {
                    allowed = candidate;
                }
            }
        } else {
            let new_left = left + dx;
            let col_start = (new_left / tile_size).floor() as i32;
            let col_end = ((left - 0.001) / tile_size).floor() as i32;
            for col in col_start..=col_end {
                for row in row_start..=row_end {
                    let flags = self.tilemap.flags_at(col, row);
                    if flags & TILE_SOLID == 0 {
                        continue;
                    }
                    let boundary = (col + 1) as f32 * tile_size;
                    if boundary <= left + 0.001 && boundary >= new_left - 0.001 {
                        let candidate = (left - boundary).max(0.0);
                        if candidate < allowed {
                            allowed = candidate;
                        }
                    }
                }
            }
            if min_x > *x - allowed {
                let candidate = (*x - min_x).max(0.0);
                if candidate < allowed {
                    allowed = candidate;
                }
            }
        }

        let sweep_rect = if dx > 0.0 {
            Rect {
                left,
                top,
                right: right + dx,
                bottom,
            }
        } else {
            Rect {
                left: left + dx,
                top,
                right,
                bottom,
            }
        };
        self.spatial.query(sweep_rect, &mut self.candidates);
        for candidate_index in 0..self.candidates.len() {
            let other_index = self.candidates[candidate_index];
            if other_index == index {
                continue;
            }
            let other_entity = &self.entities[other_index];
            let Some(other_body) = other_entity.body else {
                continue;
            };
            if other_body.trigger {
                continue;
            }
            if !layers_collide(body.layer, body.mask, other_body.layer, other_body.mask) {
                continue;
            }
            let rect = Rect::from_entity(other_entity);
            if rect.top >= bottom - 0.001 || rect.bottom <= top + 0.001 {
                continue;
            }
            let candidate = if dx > 0.0 {
                if rect.left >= right - 0.001 && rect.left <= right + dx + 0.001 {
                    Some((rect.left - right).max(0.0))
                } else {
                    None
                }
            } else if rect.right <= left + 0.001 && rect.right >= left + dx - 0.001 {
                Some((left - rect.right).max(0.0))
            } else {
                None
            };
            if let Some(candidate) = candidate {
                if candidate < allowed {
                    allowed = candidate;
                    other = other_entity.id;
                }
            }
        }

        *x += sign * allowed;
        SweepHit {
            blocked: allowed < dx.abs() - 0.0001,
            other,
            down: false,
            up: false,
        }
    }

    fn sweep_y(
        &mut self,
        index: usize,
        body: BodyConfig,
        x: f32,
        y: &mut f32,
        dy: f32,
    ) -> SweepHit {
        if dy == 0.0 {
            return SweepHit::NONE;
        }
        let tile_size = self.tilemap.tile_size() as f32;
        let left = x + body.offset_x;
        let top = *y + body.offset_y;
        let right = left + body.width;
        let bottom = top + body.height;
        let min_y = -body.offset_y;
        let max_y = self.bounds_height - body.offset_y - body.height;
        let prev_bottom = bottom;
        let mut allowed = dy.abs();
        let mut other = Id(0);

        let col_start = ((left + 0.001) / tile_size).floor() as i32;
        let col_end = ((right - 0.001) / tile_size).floor() as i32;
        if dy > 0.0 {
            let new_bottom = bottom + dy;
            let row_start = ((bottom - 0.001) / tile_size).floor() as i32;
            let row_end = (new_bottom / tile_size).floor() as i32;
            for row in row_start..=row_end {
                for col in col_start..=col_end {
                    let flags = self.tilemap.flags_at(col, row);
                    let solid = flags & TILE_SOLID != 0;
                    let one_way =
                        flags & TILE_ONE_WAY != 0 && prev_bottom <= row as f32 * tile_size + 0.001;
                    let slope_right = flags & TILE_SLOPE_RIGHT != 0;
                    let slope_left = flags & TILE_SLOPE_LEFT != 0;
                    if !solid && !one_way && !slope_right && !slope_left {
                        continue;
                    }
                    let boundary = if slope_right || slope_left {
                        let center = x + body.offset_x + body.width / 2.0;
                        let t = (center / tile_size - col as f32).clamp(0.0, 1.0);
                        if slope_right {
                            (row as f32 + (1.0 - t)) * tile_size
                        } else {
                            (row as f32 + t) * tile_size
                        }
                    } else {
                        row as f32 * tile_size
                    };
                    if boundary >= bottom - 0.001 && boundary <= new_bottom + 0.001 {
                        let candidate = (boundary - bottom).max(0.0);
                        if candidate < allowed {
                            allowed = candidate;
                        }
                    }
                }
            }
            if max_y < *y + allowed {
                let candidate = (max_y - *y).max(0.0);
                if candidate < allowed {
                    allowed = candidate;
                }
            }
        } else {
            let new_top = top + dy;
            let row_start = (new_top / tile_size).floor() as i32;
            let row_end = ((top - 0.001) / tile_size).floor() as i32;
            for row in row_start..=row_end {
                for col in col_start..=col_end {
                    let flags = self.tilemap.flags_at(col, row);
                    if flags & TILE_SOLID == 0 {
                        continue;
                    }
                    let boundary = (row + 1) as f32 * tile_size;
                    if boundary <= top + 0.001 && boundary >= new_top - 0.001 {
                        let candidate = (top - boundary).max(0.0);
                        if candidate < allowed {
                            allowed = candidate;
                        }
                    }
                }
            }
            if min_y > *y - allowed {
                let candidate = (*y - min_y).max(0.0);
                if candidate < allowed {
                    allowed = candidate;
                }
            }
        }

        let sweep_rect = if dy > 0.0 {
            Rect {
                left,
                top,
                right,
                bottom: bottom + dy,
            }
        } else {
            Rect {
                left,
                top: top + dy,
                right,
                bottom,
            }
        };
        self.spatial.query(sweep_rect, &mut self.candidates);
        for candidate_index in 0..self.candidates.len() {
            let other_index = self.candidates[candidate_index];
            if other_index == index {
                continue;
            }
            let other_entity = &self.entities[other_index];
            let Some(other_body) = other_entity.body else {
                continue;
            };
            if other_body.trigger {
                continue;
            }
            if !layers_collide(body.layer, body.mask, other_body.layer, other_body.mask) {
                continue;
            }
            let rect = Rect::from_entity(other_entity);
            if rect.left >= right - 0.001 || rect.right <= left + 0.001 {
                continue;
            }
            let candidate = if dy > 0.0 {
                if rect.top >= bottom - 0.001 && rect.top <= bottom + dy + 0.001 {
                    Some((rect.top - bottom).max(0.0))
                } else {
                    None
                }
            } else if rect.bottom <= top + 0.001 && rect.bottom >= top + dy - 0.001 {
                Some((top - rect.bottom).max(0.0))
            } else {
                None
            };
            if let Some(candidate) = candidate {
                if candidate < allowed {
                    allowed = candidate;
                    other = other_entity.id;
                }
            }
        }

        if dy > 0.0 {
            *y += allowed;
            SweepHit {
                blocked: allowed < dy.abs() - 0.0001,
                other,
                down: allowed < dy.abs() - 0.0001,
                up: false,
            }
        } else {
            *y -= allowed;
            SweepHit {
                blocked: allowed < dy.abs() - 0.0001,
                other,
                down: false,
                up: allowed < dy.abs() - 0.0001,
            }
        }
    }

    fn update_triggers_and_hazards(&mut self) {
        self.next_triggers.clear();
        for order_index in 0..self.order.len() {
            let index = self.order[order_index];
            let entity = self.entities[index];
            let Some(body) = entity.body else {
                continue;
            };
            let rect = effective_rect(&entity);
            self.spatial.query(rect, &mut self.candidates);
            for candidate_index in 0..self.candidates.len() {
                let other_index = self.candidates[candidate_index];
                if other_index == index {
                    continue;
                }
                let other = &self.entities[other_index];
                let Some(other_body) = other.body else {
                    continue;
                };
                if !(body.trigger || other_body.trigger) {
                    continue;
                }
                if !layers_collide(body.layer, body.mask, other_body.layer, other_body.mask) {
                    continue;
                }
                if !rect.overlaps(&effective_rect(other)) {
                    continue;
                }
                let a = entity.id.raw();
                let b = other.id.raw();
                let pair = if a <= b { (a, b) } else { (b, a) };
                self.next_triggers.push(pair);
            }
            if !body.trigger {
                self.check_tile_hazards(entity.id, &rect);
            }
        }
        self.next_triggers.sort_unstable();
        self.next_triggers.dedup();

        let mut prev_index = 0;
        let mut next_index = 0;
        while prev_index < self.prev_triggers.len() && next_index < self.next_triggers.len() {
            let prev = self.prev_triggers[prev_index];
            let next = self.next_triggers[next_index];
            if prev < next {
                self.events.push(SimEvent {
                    kind: SimEventKind::TriggerExit,
                    entity: Id(prev.0),
                    other: Id(prev.1),
                });
                prev_index += 1;
            } else if next < prev {
                self.events.push(SimEvent {
                    kind: SimEventKind::TriggerEnter,
                    entity: Id(next.0),
                    other: Id(next.1),
                });
                next_index += 1;
            } else {
                prev_index += 1;
                next_index += 1;
            }
        }
        while prev_index < self.prev_triggers.len() {
            let prev = self.prev_triggers[prev_index];
            self.events.push(SimEvent {
                kind: SimEventKind::TriggerExit,
                entity: Id(prev.0),
                other: Id(prev.1),
            });
            prev_index += 1;
        }
        while next_index < self.next_triggers.len() {
            let next = self.next_triggers[next_index];
            self.events.push(SimEvent {
                kind: SimEventKind::TriggerEnter,
                entity: Id(next.0),
                other: Id(next.1),
            });
            next_index += 1;
        }
        std::mem::swap(&mut self.prev_triggers, &mut self.next_triggers);
    }

    fn check_tile_hazards(&mut self, entity: Id, rect: &Rect) {
        let tile_size = self.tilemap.tile_size() as f32;
        let col_start = (rect.left / tile_size).floor() as i32;
        let col_end = ((rect.right - 0.001) / tile_size).floor() as i32;
        let row_start = (rect.top / tile_size).floor() as i32;
        let row_end = ((rect.bottom - 0.001) / tile_size).floor() as i32;
        for row in row_start..=row_end {
            for col in col_start..=col_end {
                let flags = self.tilemap.flags_at(col, row);
                if flags & TILE_HAZARD != 0 {
                    self.events.push(SimEvent {
                        kind: SimEventKind::Hazard,
                        entity,
                        other: Id(0),
                    });
                    return;
                }
            }
        }
    }

    fn write_state_buffer(&mut self) {
        for (index, entity) in self.entities.iter().enumerate() {
            let o = index * STATE_FLOATS_PER_ENTITY;
            self.state_buffer[o] = entity.id.0 as f32;
            self.state_buffer[o + 1] = entity.x;
            self.state_buffer[o + 2] = entity.y;
            self.state_buffer[o + 3] = entity.vx;
            self.state_buffer[o + 4] = entity.vy;
            self.state_buffer[o + 5] = entity.rotation;
            self.state_buffer[o + 6] = entity.scale_x;
            self.state_buffer[o + 7] = entity.scale_y;
        }
    }

    fn compute_hash(&self) -> u32 {
        let mut hash = 0x811c_9dc5_u32;
        fn mix(hash: &mut u32, value: u32) {
            *hash ^= value;
            *hash = hash.wrapping_mul(0x0100_0193);
        }
        mix(&mut hash, (self.tick & 0xffff_ffff) as u32);
        mix(&mut hash, (self.tick >> 32) as u32);
        mix(&mut hash, self.input);
        if self.entities.iter().any(|entity| entity.player_slot == 1) {
            mix(&mut hash, self.input_p2);
        }
        mix(&mut hash, (self.rng.state() & 0xffff_ffff) as u32);
        mix(&mut hash, (self.rng.state() >> 32) as u32);
        for entity in &self.entities {
            mix(&mut hash, entity.id.0 as u32);
            mix(&mut hash, entity.x.to_bits());
            mix(&mut hash, entity.y.to_bits());
            mix(&mut hash, entity.vx.to_bits());
            mix(&mut hash, entity.vy.to_bits());
            mix(&mut hash, u32::from(entity.grounded));
            if entity.runner.is_some() {
                mix(&mut hash, entity.runner_clock.to_bits());
                mix(&mut hash, entity.slide_timer.to_bits());
                mix(&mut hash, u32::from(entity.sliding));
            }
        }
        hash
    }
}

fn effective_rect(entity: &SimEntity) -> Rect {
    let mut body = entity.body.unwrap_or_default();
    if entity.sliding {
        let slide_h = (body.height * 0.5).max(1.0);
        body.offset_y += body.height - slide_h;
        body.height = slide_h;
    }
    let left = entity.x + body.offset_x;
    let top = entity.y + body.offset_y;
    Rect {
        left,
        top,
        right: left + body.width,
        bottom: top + body.height,
    }
}

fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    let delta = target - current;
    if delta.abs() <= max_delta {
        target
    } else if delta > 0.0 {
        current + max_delta
    } else {
        current - max_delta
    }
}

#[cfg(test)]
fn tile_map_with_floor(height_tiles: u32, width_tiles: u32, tile: u16) -> TileMapCollision {
    let mut map = TileMapCollision::new(width_tiles * 32, height_tiles * 32, 32);
    for x in 0..width_tiles {
        map.set_tile(x, height_tiles - 1, tile);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(x: f32, y: f32) -> SimEntity {
        SimEntity::new(Id(1), x, y, 0.0, 1.0, 1.0)
            .with_body(BodyConfig::default())
            .with_motor(MotorConfig::default())
            .as_player()
    }

    fn flat_world_seed(motor: MotorConfig, seed: u64) -> Simulation {
        let mut hero = player(64.0, 13.0 * 32.0 - 32.0);
        hero.motor = Some(motor);
        let map = tile_map_with_floor(14, 30, 1);
        Simulation::new_with_tiles(960.0, 448.0, vec![hero], seed, map)
    }

    fn flat_world(motor: MotorConfig) -> Simulation {
        flat_world_seed(motor, 7)
    }

    fn settle(sim: &mut Simulation, ticks: usize) {
        sim.set_input(0);
        for _ in 0..ticks {
            sim.step();
        }
    }

    #[test]
    fn simulation_is_deterministic_for_same_input_stream() {
        let motor = MotorConfig::default();
        let run = |seed: u64| {
            let mut sim = flat_world_seed(motor, seed);
            let inputs = [
                ACTION_RIGHT,
                ACTION_RIGHT | ACTION_JUMP,
                ACTION_LEFT,
                ACTION_RUN | ACTION_LEFT,
            ];
            for i in 0..120_u32 {
                sim.set_input(inputs[(i / 15) as usize % inputs.len()]);
                sim.step();
            }
            sim.tick_hash()
        };
        assert_eq!(run(1403657293), run(1403657293));
        assert_ne!(run(1403657293), run(1403657294));
    }

    #[test]
    fn player_runs_with_acceleration_and_friction_stops() {
        let mut sim = flat_world(MotorConfig::default());
        settle(&mut sim, 5);
        sim.set_input(ACTION_RIGHT);
        for _ in 0..30 {
            sim.step();
        }
        let hero = sim.entities()[0];
        assert!(hero.vx > 100.0, "hero should accelerate right: {}", hero.vx);
        assert!(hero.x > 90.0);
        sim.set_input(0);
        for _ in 0..12 {
            sim.step();
        }
        assert!(
            sim.entities()[0].vx.abs() < 1.0,
            "friction should stop hero"
        );
    }

    #[test]
    fn jump_height_feel_is_pinned_within_one_pixel() {
        let motor = MotorConfig {
            jump_power: 560.0,
            ..MotorConfig::default()
        };
        let mut sim = flat_world(motor);
        settle(&mut sim, 5);
        let ground_y = sim.entities()[0].y;
        sim.set_input(ACTION_JUMP);
        let mut min_y = ground_y;
        for _ in 0..90 {
            sim.step();
            min_y = min_y.min(sim.entities()[0].y);
        }
        let height = ground_y - min_y;
        assert!((height - 83.17).abs() <= 1.0, "jump height was {height}px");
    }

    #[test]
    fn variable_jump_height_tap_is_shorter_than_hold() {
        let held = {
            let mut sim = flat_world(MotorConfig::default());
            settle(&mut sim, 5);
            let ground = sim.entities()[0].y;
            sim.set_input(ACTION_JUMP);
            let mut min_y = ground;
            for _ in 0..70 {
                sim.step();
                min_y = min_y.min(sim.entities()[0].y);
            }
            ground - min_y
        };
        let tapped = {
            let mut sim = flat_world(MotorConfig::default());
            settle(&mut sim, 5);
            let ground = sim.entities()[0].y;
            sim.set_input(ACTION_JUMP);
            for _ in 0..5 {
                sim.step();
            }
            sim.set_input(0);
            let mut min_y = ground;
            for _ in 0..65 {
                sim.step();
                min_y = min_y.min(sim.entities()[0].y);
            }
            ground - min_y
        };
        assert!(tapped + 8.0 < held, "tapped {tapped} vs held {held}");
    }

    #[test]
    fn coyote_jump_succeeds_at_90ms_and_fails_at_130ms() {
        // Ledge at x = 0..32, floor row 13; hero walks off to the right.
        let run = |wait_ticks: usize| -> bool {
            let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
            map.set_tile(0, 13, 1);
            let mut hero = player(4.0, 13.0 * 32.0 - 32.0);
            let m = MotorConfig {
                move_speed: 180.0,
                ..MotorConfig::default()
            };
            hero.motor = Some(m);
            let mut sim = Simulation::new_with_tiles(30.0 * 32.0, 14.0 * 32.0, vec![hero], 3, map);
            sim.set_input(ACTION_RIGHT);
            let mut left_ticks = None;
            for tick in 0..120 {
                sim.step();
                if !sim.entities()[0].is_grounded() {
                    left_ticks = Some(tick);
                    break;
                }
            }
            assert!(left_ticks.is_some(), "hero should walk off the ledge");
            for _ in 0..wait_ticks {
                sim.set_input(0);
                sim.step();
            }
            sim.set_input(ACTION_JUMP);
            sim.step();
            sim.entities()[0].vy < -100.0
        };
        assert!(run(5), "coyote jump should fire at ~90ms");
        assert!(!run(8), "coyote jump should fail at ~130ms");
    }

    #[test]
    fn buffered_jump_fires_on_landing() {
        // Near landing: press jump in the last few ticks before floor contact.
        let mut near = {
            let map = tile_map_with_floor(14, 30, 1);
            let hero = player(64.0, 13.0 * 32.0 - 32.0 - 8.0);
            Simulation::new_with_tiles(960.0, 448.0, vec![hero], 9, map)
        };
        near.set_input(0);
        near.step();
        near.set_input(ACTION_JUMP);
        near.step();
        near.set_input(0);
        let mut fired = false;
        for _ in 0..12 {
            near.step();
            if near.entities()[0].vy < -100.0 {
                fired = true;
                break;
            }
        }
        assert!(fired, "buffered jump should fire when pressed near landing");

        // Stale press 100px above the floor must expire before landing.
        let mut stale = {
            let map = tile_map_with_floor(14, 30, 1);
            let hero = player(64.0, 13.0 * 32.0 - 32.0 - 100.0);
            Simulation::new_with_tiles(960.0, 448.0, vec![hero], 9, map)
        };
        stale.set_input(ACTION_JUMP);
        stale.step();
        stale.set_input(0);
        let mut stale_fired = false;
        for _ in 0..90 {
            stale.step();
            if stale.entities()[0].vy < -100.0 {
                stale_fired = true;
                break;
            }
        }
        assert!(
            !stale_fired,
            "stale jump press should expire before landing"
        );
    }

    #[test]
    fn one_way_platform_allows_jump_through_and_landing_from_above() {
        let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for x in 0..30 {
            map.set_tile(x, 13, 1);
        }
        // One-way platform row 10 above hero.
        for x in 4..8 {
            map.set_tile(x, 10, 4);
        }
        let mut hero = player(5.0 * 32.0, 13.0 * 32.0 - 32.0);
        let motor = MotorConfig {
            jump_power: 620.0,
            ..MotorConfig::default()
        };
        hero.motor = Some(motor);
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 5, map);
        settle(&mut sim, 3);
        sim.set_input(ACTION_JUMP);
        let mut passed_through = false;
        for _ in 0..90 {
            sim.step();
            if sim.entities()[0].y + 32.0 <= 10.0 * 32.0 - 0.5 {
                passed_through = true;
                break;
            }
        }
        assert!(
            passed_through,
            "hero should jump up through one-way platform"
        );
        sim.set_input(0);
        let mut landed_row = None;
        for _ in 0..90 {
            sim.step();
            if sim.entities()[0].is_grounded() {
                landed_row = Some((sim.entities()[0].y / 32.0).round() as i32);
                break;
            }
        }
        assert_eq!(landed_row, Some(9), "hero should land on top of row 10");
    }

    #[test]
    fn slope_climb_follows_45_degree_surface_and_stays_grounded() {
        let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for x in 0..30 {
            map.set_flags(x, 13, TILE_SOLID);
        }
        for x in 11..22 {
            map.set_flags(x, 12, TILE_SOLID);
        }
        map.set_flags(10, 12, TILE_SLOPE_RIGHT);
        let hero = player(7.0 * 32.0, 13.0 * 32.0 - 32.0);
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 9, map);
        settle(&mut sim, 3);
        sim.set_input(ACTION_RIGHT);
        let mut saw_rise = false;
        for _ in 0..110 {
            sim.step();
            let entity = sim.entities()[0];
            if entity.y < 13.0 * 32.0 - 32.0 - 8.0 {
                saw_rise = true;
            }
            assert!(
                entity.y >= 12.0 * 32.0 - 32.0 - 0.5,
                "hero must stay on slope surface"
            );
        }
        let entity = sim.entities()[0];
        assert!(saw_rise, "hero walked up the 45-degree slope");
        assert!(
            entity.x > 11.0 * 32.0 && entity.y <= 12.0 * 32.0 - 32.0 + 0.5,
            "hero reached the raised platform: x={} y={}",
            entity.x,
            entity.y
        );
        assert!(
            entity.is_grounded(),
            "hero stays grounded on the slope plateau"
        );
    }

    #[test]
    fn conveyor_moves_grounded_player_and_ice_reduces_friction() {
        let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for x in 0..30 {
            map.set_flags(x, 13, TILE_SOLID);
        }
        for x in 4..10 {
            map.set_cell(x, 13, TILE_SOLID, 140.0);
        }
        let hero = player(5.0 * 32.0, 13.0 * 32.0 - 32.0);
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 4, map);
        settle(&mut sim, 2);
        let start_x = sim.entities()[0].x;
        sim.set_input(0);
        for _ in 0..30 {
            sim.step();
        }
        assert!(
            sim.entities()[0].x > start_x + 10.0,
            "conveyor moves a standing player right"
        );

        let mut ice_map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for x in 0..30 {
            ice_map.set_flags(
                x,
                13,
                if (4..10).contains(&x) {
                    TILE_SOLID | TILE_ICE
                } else {
                    TILE_SOLID
                },
            );
        }
        let hero = player(5.0 * 32.0, 13.0 * 32.0 - 32.0);
        let mut ice_sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 4, ice_map);
        settle(&mut ice_sim, 2);
        ice_sim.set_input(ACTION_RIGHT);
        for _ in 0..20 {
            ice_sim.step();
        }
        ice_sim.set_input(0);
        for _ in 0..10 {
            ice_sim.step();
        }
        assert!(
            ice_sim.entities()[0].vx.abs() > 20.0,
            "ice keeps momentum after releasing input"
        );
    }

    #[test]
    fn entity_entity_layers_and_triggers_emit_events() {
        let map = tile_map_with_floor(14, 30, 1);
        let mut hero = player(64.0, 13.0 * 32.0 - 32.0);
        hero.body = Some(BodyConfig {
            layer: LAYER_PLAYER,
            mask: TEMPLATE_MASK_PLAYER,
            ..BodyConfig::default()
        });
        let trigger =
            SimEntity::new(Id(2), 64.0, 13.0 * 32.0 - 32.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
                kind: SimBodyKind::Static,
                trigger: true,
                layer: LAYER_TRIGGER,
                mask: TEMPLATE_MASK_PICKUP,
                ..BodyConfig::default()
            });
        let solid =
            SimEntity::new(Id(3), 200.0, 13.0 * 32.0 - 32.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
                kind: SimBodyKind::Static,
                layer: LAYER_WORLD,
                mask: TEMPLATE_MASK_WORLD,
                ..BodyConfig::default()
            });
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero, trigger, solid], 11, map);
        sim.step();
        let enter = sim
            .events()
            .iter()
            .any(|event| event.kind == SimEventKind::TriggerEnter);
        assert!(enter, "trigger enter event expected: {:?}", sim.events());
        sim.set_input(ACTION_RIGHT);
        let mut hit_solid = false;
        for _ in 0..120 {
            sim.step();
            if sim
                .events()
                .iter()
                .any(|event| event.kind == SimEventKind::Collision && event.other == Id(3))
            {
                hit_solid = true;
                break;
            }
        }
        assert!(hit_solid, "solid entity collision event expected");
        assert!(sim.entities()[0].x + 32.0 <= 200.001);
    }

    #[test]
    fn state_buffer_matches_entity_records_without_reallocating() {
        let mut sim = flat_world(MotorConfig::default());
        let ptr = sim.state_floats().as_ptr();
        let events_cap = sim.events.capacity();
        let bucket_caps: Vec<usize> = sim.spatial.buckets.iter().map(|b| b.capacity()).collect();
        sim.set_input(ACTION_RIGHT | ACTION_DOWN);
        for _ in 0..120 {
            sim.step();
        }
        assert_eq!(ptr, sim.state_floats().as_ptr());
        assert_eq!(sim.events.capacity(), events_cap);
        let after: Vec<usize> = sim.spatial.buckets.iter().map(|b| b.capacity()).collect();
        assert_eq!(after, bucket_caps, "spatial hash buckets should be pooled");
        assert_eq!(sim.state_floats().len(), STATE_FLOATS_PER_ENTITY);
        let hero = sim.entities()[0];
        assert_eq!(sim.state_floats()[0], hero.id.0 as f32);
        assert_eq!(sim.state_floats()[1], hero.x);
        assert_eq!(sim.state_floats()[2], hero.y);
    }

    #[test]
    fn fast_mover_does_not_tunnel_through_thin_wall() {
        // 8px thin wall built from tile at column 10, body 4px wide moving 4000px/s.
        let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for row in 0..14 {
            map.set_tile(10, row, 1);
        }
        let body = BodyConfig {
            kind: SimBodyKind::Dynamic,
            width: 4.0,
            height: 4.0,
            offset_x: 0.0,
            offset_y: 0.0,
            layer: LAYER_WORLD,
            mask: TEMPLATE_MASK_PLAYER,
            trigger: false,
        };
        let mut bullet = SimEntity::new(Id(1), 8.0, 64.0, 0.0, 1.0, 1.0).with_body(body);
        bullet.motor = None;
        bullet.vx = 4000.0;
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![bullet], 2, map);
        for _ in 0..30 {
            sim.step();
        }
        assert!(
            sim.entities()[0].x + 4.0 <= 10.0 * 32.0 + 0.01,
            "bullet tunneled through wall: x={}",
            sim.entities()[0].x
        );
    }
    #[test]
    fn ladder_lets_player_climb_up_and_slide_down_slowly() {
        let mut map = TileMapCollision::new(30 * 32, 14 * 32, 32);
        for x in 0..30 {
            map.set_flags(x, 13, TILE_SOLID);
        }
        for row in 7..13 {
            map.set_flags(5, row, TILE_LADDER);
        }
        let hero = player(5.0 * 32.0, 13.0 * 32.0 - 32.0);
        let mut sim = Simulation::new_with_tiles(960.0, 448.0, vec![hero], 4, map);
        settle(&mut sim, 2);
        let start_y = sim.entities()[0].y;
        sim.set_input(ACTION_UP);
        for _ in 0..30 {
            sim.step();
        }
        assert!(
            sim.entities()[0].y < start_y - 50.0,
            "holding up climbs the ladder: y={}",
            sim.entities()[0].y
        );
        assert!(
            sim.entities()[0].vy > -200.0 && sim.entities()[0].vy <= 0.0,
            "ladder climb speed is controlled"
        );
    }
}
