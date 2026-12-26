//! Physics tick benchmarks (docs/10 budgets):
//! - 100 dynamics: <= 0.5 ms
//! - 500 dynamics + 10k tiles: <= 2 ms PC
use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use pixia_ir::Id;
use pixia_physics::{BodyConfig, MotorConfig, SimEntity, Simulation, TileMapCollision};

fn world(dynamics: usize) -> Simulation {
    // 100 x 100 tiles = 10,000 tile cells.
    let mut map = TileMapCollision::new(3200, 3200, 32);
    for x in 0..100 {
        for y in 0..100 {
            if y == 99 || y % 7 == 0 {
                map.set_tile(x, y, 1);
            }
        }
    }
    let mut entities = Vec::with_capacity(dynamics);
    for index in 0..dynamics {
        let col = (index % 20) as f32;
        let row = ((index / 20) % 10) as f32;
        let mut entity = SimEntity::new(
            Id((index + 1) as u64),
            40.0 + col * 48.0,
            40.0 + row * 48.0,
            0.0,
            1.0,
            1.0,
        )
        .with_body(BodyConfig::default())
        .with_motor(MotorConfig::default());
        if index == 0 {
            entity = entity.as_player();
        }
        entities.push(entity);
    }
    Simulation::new_with_tiles(3200.0, 3200.0, entities, 42, map)
}

fn bench_tick(c: &mut Criterion) {
    let mut group = c.benchmark_group("physics_tick");
    for (label, count) in [
        ("100_dynamics_10k_tiles", 100),
        ("500_dynamics_10k_tiles", 500),
    ] {
        let mut sim = world(count);
        group.bench_function(label, |b| {
            b.iter(|| {
                sim.set_input(if sim.tick_count() % 2 == 0 { 2 } else { 16 });
                sim.step();
                black_box(sim.tick_hash())
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_tick);
criterion_main!(benches);
