//! Deterministic fixed-step simulation shared by editor preview and WASM export.
//!
//! Contract (docs/01, docs/05, docs/09):
//! - Fixed 60 Hz timestep; same project + same input stream ⇒ same result.
//! - No wall-clock, no HashMap iteration, no nondeterministic math in tick paths.
//! - One implementation: native in the editor, `wasm32-unknown-unknown` in export.
//!
//! Stage 00 holds the shared types and constants; stage 05 adds the platformer
//! motor and collision solver.

use pixia_ir::Id;

mod puzzle;
mod rng;
mod runner;
mod shooter;
mod sim;
pub use puzzle::{
    puzzle_warnings, scene_puzzle_def, solve_puzzle, solve_puzzle_path, PuzzleDef, PuzzleGame,
    PuzzleState,
};
pub use rng::Pcg32;
pub use runner::{generate_runner_chunk, runner_chunk_reachable};
pub use shooter::{
    bullet_hits, can_damage, Bullet, BulletHit, BulletPool, ShooterTarget, Team,
    DEFAULT_BULLET_CAPACITY, MAX_SHOOTER_BULLETS,
};
pub use sim::{
    layers_collide, tile_flags, BodyConfig, CrumbleConfig, MotorConfig, PlatformConfig,
    RunnerConfig, SimBodyKind, SimEntity, SimEvent, SimEventKind, SimSaveState, Simulation,
    TileMapCollision, TopDownConfig, ACTION_DASH, ACTION_DOWN, ACTION_JUMP, ACTION_LEFT,
    ACTION_RIGHT, ACTION_RUN, ACTION_UP, ALL_ACTIONS, DEFAULT_SEED, LAYER_ENEMY, LAYER_PICKUP,
    LAYER_PLAYER, LAYER_TRIGGER, LAYER_WORLD, STATE_FLOATS_PER_ENTITY, TEMPLATE_MASK_ENEMY,
    TEMPLATE_MASK_PICKUP, TEMPLATE_MASK_PLAYER, TEMPLATE_MASK_WORLD, TILE_HAZARD, TILE_ICE,
    TILE_LADDER, TILE_ONE_WAY, TILE_SLOPE_LEFT, TILE_SLOPE_RIGHT, TILE_SOLID, TILE_SPRING,
    TILE_TRIGGER, TILE_WATER,
};

pub const TICK_HZ: u32 = 60;
pub const FIXED_DT: f32 = 1.0 / TICK_HZ as f32;

/// 2D vector in world pixels. Deterministic, `Copy`, no heap allocation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Minimal body snapshot for future motor/collision stages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub id: Id,
    pub position: Vec2,
    pub velocity: Vec2,
    pub half_extents: Vec2,
}

/// Converts elapsed seconds to the deterministic tick index (floor).
pub fn tick_index(elapsed_seconds: f64) -> u64 {
    if elapsed_seconds <= 0.0 {
        return 0;
    }
    (elapsed_seconds * TICK_HZ as f64).floor() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_step_is_sixty_hz() {
        assert_eq!(TICK_HZ, 60);
        assert!((FIXED_DT - 1.0 / 60.0).abs() < f32::EPSILON);
        assert_eq!(tick_index(0.0), 0);
        assert_eq!(tick_index(1.0), 60);
        assert_eq!(tick_index(-2.0), 0);
    }
}
