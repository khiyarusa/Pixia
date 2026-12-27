//! Runner chunk reachability + deterministic chunk generator (stage 21).
//!
//! Reachability is computed from the real `RunnerConfig` jump physics so a
//! chunk that passes validation can always be cleared at the lowest run speed.
use crate::sim::RunnerConfig;
use pixia_ir::{Id, RunnerChunk, RUNNER_MAX_GAP_TILES, RUNNER_MAX_JUMP_TILES, RUNNER_TILE};

/// Validates that every gap/obstacle in a chunk is clearable by the runner
/// motor preset (uses the conservative base-speed jump distance).
pub fn runner_chunk_reachable(chunk: &RunnerChunk, config: &RunnerConfig) -> Result<(), String> {
    let max_gap_px = (config.min_jump_distance() - 8.0).max(0.0);
    let gap_px = chunk.gap_tiles as f32 * RUNNER_TILE;
    if chunk.gap_tiles > 0 && gap_px > max_gap_px + 0.001 {
        return Err(format!(
            "chunk {} gap of {} tiles ({}px) exceeds reachable {}px at base speed",
            chunk.id, chunk.gap_tiles, gap_px, max_gap_px
        ));
    }
    let max_height_px = (config.jump_height() - 8.0).max(0.0);
    let height_px = chunk.obstacle_height as f32 * RUNNER_TILE;
    if chunk.obstacle_height > 0 && height_px > max_height_px + 0.001 {
        return Err(format!(
            "chunk {} obstacle of {} tiles ({}px) exceeds jump apex {}px",
            chunk.id, chunk.obstacle_height, height_px, max_height_px
        ));
    }
    Ok(())
}

/// Deterministic splitmix64 step for the chunk generator (not used in ticks).
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Generates one always-traversable runner chunk for a difficulty band.
/// Same seed + difficulty + id + name always yields the same chunk.
pub fn generate_runner_chunk(
    seed: u64,
    difficulty: f32,
    id: Id,
    name: impl Into<String>,
) -> RunnerChunk {
    let difficulty = if difficulty.is_finite() {
        difficulty.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut state = seed ^ 0x5255_4e4e_4552_0001 ^ id.raw().wrapping_mul(0x9e37);
    let r1 = splitmix(&mut state);
    let r2 = splitmix(&mut state);
    let r3 = splitmix(&mut state);
    let r4 = splitmix(&mut state);

    let width_tiles = 22 + (r1 % 7) as u32; // 22..=28 tiles
    let gap_start = 4 + ((r1 >> 8) % 3) as u32; // 4..=6
    let gap_cap = RUNNER_MAX_GAP_TILES.min(1 + (difficulty * 3.0).round() as u32);
    let gap_tiles = if difficulty < 0.08 {
        0
    } else {
        1 + ((r2 % u64::from(gap_cap.max(1))) as u32).min(gap_cap.saturating_sub(1))
    };
    let gap_tiles = gap_tiles.min(RUNNER_MAX_GAP_TILES);
    let gap_end = gap_start + gap_tiles;

    let mut obstacle_tile = 0_u32;
    let mut obstacle_height = 0_u32;
    if (r3 % 100) < 55 + (difficulty * 40.0) as u64 {
        let max_h = if difficulty < 0.35 {
            1
        } else {
            RUNNER_MAX_JUMP_TILES
        };
        obstacle_height = 1 + ((r3 >> 16) as u32 % max_h).min(max_h.saturating_sub(1));
        // Leave at least 6 tiles after the gap so a full-speed jump lands
        // with room to jump again before the obstacle.
        obstacle_tile = (gap_end + 6 + ((r3 >> 24) % 2) as u32).min(width_tiles - 3);
        if gap_tiles > 0 && obstacle_tile <= gap_end {
            obstacle_tile = gap_end + 1;
        }
    }

    let mut slide_tile = 0_u32;
    let mut slide_clearance = 0_u32;
    if (r4 % 100) < 30 + (difficulty * 55.0) as u64 {
        let candidate = if obstacle_tile > 0 {
            obstacle_tile + 3 + ((r4 >> 12) % 2) as u32
        } else {
            gap_end + 5 + ((r4 >> 12) % 3) as u32
        };
        if candidate + 2 < width_tiles {
            slide_tile = candidate;
            slide_clearance = 1;
        }
    }

    let coins = 1 + ((r2 >> 32) % 3) as u32;
    RunnerChunk {
        id,
        name: name.into(),
        width_tiles,
        difficulty,
        gap_start,
        gap_tiles,
        obstacle_tile,
        obstacle_height,
        slide_tile,
        slide_clearance,
        coins,
    }
}
