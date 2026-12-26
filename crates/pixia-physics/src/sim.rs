//! Stage 04 deterministic simulation skeleton shared by native tests and WASM.
//! Stage 05 replaces the movement stub with the platformer motor + collision.

use pixia_ir::Id;

use crate::{Pcg32, FIXED_DT};

pub const ACTION_LEFT: u32 = 1 << 0;
pub const ACTION_RIGHT: u32 = 1 << 1;
pub const ACTION_UP: u32 = 1 << 2;
pub const ACTION_DOWN: u32 = 1 << 3;
pub const ACTION_JUMP: u32 = 1 << 4;
pub const ACTION_RUN: u32 = 1 << 5;
pub const ALL_ACTIONS: u32 =
    ACTION_LEFT | ACTION_RIGHT | ACTION_UP | ACTION_DOWN | ACTION_JUMP | ACTION_RUN;

pub const STATE_FLOATS_PER_ENTITY: usize = 8;
pub const DEFAULT_SEED: u64 = 0x5049_5849_4121_0001;

/// One simulated entity (Transform + optional motor flags in later stages).
#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub move_speed: f32,
}

impl SimEntity {
    pub const fn new(id: Id, x: f32, y: f32, rotation: f32, scale_x: f32, scale_y: f32) -> Self {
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
            move_speed: 200.0,
        }
    }
}

/// Fixed-step world simulation. No allocation inside [`Simulation::step`].
#[derive(Debug, Clone)]
pub struct Simulation {
    entities: Vec<SimEntity>,
    bounds_width: f32,
    bounds_height: f32,
    tick: u64,
    input: u32,
    rng: Pcg32,
    state_buffer: Vec<f32>,
    tick_hash: u32,
}

impl Simulation {
    /// Requires: positive finite bounds. Ensures: state buffer preallocated.
    pub fn new(bounds_width: f32, bounds_height: f32, entities: Vec<SimEntity>, seed: u64) -> Self {
        let mut sim = Self {
            entities,
            bounds_width: bounds_width.max(1.0),
            bounds_height: bounds_height.max(1.0),
            tick: 0,
            input: 0,
            rng: Pcg32::new(seed, 0x5049_5849),
            state_buffer: Vec::with_capacity(
                // Filled once, never reallocated during tick.
                0,
            ),
            tick_hash: 0,
        };
        sim.state_buffer
            .resize(sim.entities.len() * STATE_FLOATS_PER_ENTITY, 0.0);
        sim.write_state_buffer();
        sim.tick_hash = sim.compute_hash();
        sim
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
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

    /// Advances exactly one fixed 60 Hz tick.
    ///
    /// Requires: state_buffer was preallocated in `new`.
    /// Ensures: deterministic hash, positions clamped to scene bounds.
    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        // Draw from the seeded RNG each tick so determinism covers PCG state.
        let _noise = self.rng.next_u32();

        let mut axis_x = 0_i32;
        let mut axis_y = 0_i32;
        if self.input & ACTION_LEFT != 0 {
            axis_x -= 1;
        }
        if self.input & ACTION_RIGHT != 0 {
            axis_x += 1;
        }
        if self.input & ACTION_UP != 0 {
            axis_y -= 1;
        }
        if self.input & ACTION_DOWN != 0 {
            axis_y += 1;
        }
        let speed_scale = if self.input & ACTION_RUN != 0 {
            1.5_f32
        } else {
            1.0_f32
        };
        let max_x = self.bounds_width - 1.0;
        let max_y = self.bounds_height - 1.0;

        for entity in &mut self.entities {
            if !entity.is_player {
                entity.vx = 0.0;
                entity.vy = 0.0;
                continue;
            }
            let speed = entity.move_speed * speed_scale;
            entity.vx = axis_x as f32 * speed;
            entity.vy = axis_y as f32 * speed;
            entity.x = clamp(entity.x + entity.vx * FIXED_DT, 0.0, max_x);
            entity.y = clamp(entity.y + entity.vy * FIXED_DT, 0.0, max_y);
        }

        self.write_state_buffer();
        self.tick_hash = self.compute_hash();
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
        mix(&mut hash, (self.rng.state() & 0xffff_ffff) as u32);
        mix(&mut hash, (self.rng.state() >> 32) as u32);
        for entity in &self.entities {
            mix(&mut hash, entity.id.0 as u32);
            mix(&mut hash, entity.x.to_bits());
            mix(&mut hash, entity.y.to_bits());
            mix(&mut hash, entity.vx.to_bits());
            mix(&mut hash, entity.vy.to_bits());
        }
        hash
    }
}

fn clamp(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max.max(min)
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_sim(seed: u64) -> Simulation {
        let mut hero = SimEntity::new(Id(2), 120.0, 240.5, 0.0, 1.0, 1.0);
        hero.is_player = true;
        hero.move_speed = 180.0;
        let coin = SimEntity::new(Id(3), 320.0, 180.0, 0.0, 1.0, 1.0);
        Simulation::new(960.0, 540.0, vec![hero, coin], seed)
    }

    #[test]
    fn simulation_is_deterministic_for_same_input_stream() {
        let run = |seed: u64| {
            let mut sim = demo_sim(seed);
            let inputs = [ACTION_RIGHT, ACTION_RIGHT | ACTION_LEFT, ACTION_UP, 0];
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
    fn player_moves_with_input_and_clamps_to_scene_bounds() {
        let mut sim = demo_sim(1);
        sim.set_input(ACTION_RIGHT);
        for _ in 0..60 {
            sim.step();
        }
        let hero = sim.entities()[0];
        assert!(hero.x > 120.0 && hero.x < 420.0);
        assert!((hero.vx - 180.0).abs() < 0.01);
        sim.set_input(ACTION_LEFT);
        for _ in 0..600 {
            sim.step();
        }
        assert_eq!(sim.entities()[0].x, 0.0);
    }

    #[test]
    fn state_buffer_matches_entity_records_without_reallocating() {
        let mut sim = demo_sim(5);
        let ptr = sim.state_floats().as_ptr();
        sim.set_input(ACTION_DOWN | ACTION_RUN);
        for _ in 0..10 {
            sim.step();
        }
        assert_eq!(ptr, sim.state_floats().as_ptr());
        assert_eq!(sim.state_floats().len(), 2 * STATE_FLOATS_PER_ENTITY);
        let hero = sim.entities()[0];
        assert_eq!(sim.state_floats()[0], hero.id.0 as f32);
        assert_eq!(sim.state_floats()[1], hero.x);
        assert_eq!(sim.state_floats()[2], hero.y);
        assert_eq!(sim.state_floats()[3], hero.vx);
        assert_eq!(sim.state_floats()[4], hero.vy);
    }
}
