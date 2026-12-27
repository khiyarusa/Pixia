//! Stage 21 runner physics + reachability property tests.
use pixia_ir::{Id, Project, Scene};
use pixia_physics::{
    generate_runner_chunk, runner_chunk_reachable, BodyConfig, MotorConfig, RunnerConfig,
    SimBodyKind, SimEntity, Simulation, ACTION_DOWN, ACTION_JUMP, ACTION_LEFT,
};

fn runner_sim() -> Simulation {
    let hero = SimEntity::new(Id(1), 96.0, 408.0, 0.0, 1.0, 1.0)
        .with_body(BodyConfig {
            kind: SimBodyKind::Dynamic,
            width: 24.0,
            height: 40.0,
            offset_x: 4.0,
            offset_y: -8.0,
            layer: 1,
            mask: u32::MAX,
            trigger: false,
        })
        .with_motor(MotorConfig::default())
        .with_runner(RunnerConfig::default())
        .as_player();
    let ground = SimEntity::new(Id(2), 0.0, 448.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
        kind: SimBodyKind::Static,
        width: 20000.0,
        height: 96.0,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: 1,
        mask: u32::MAX,
        trigger: false,
    });
    Simulation::new(20000.0, 544.0, vec![hero, ground], 5)
}

#[test]
fn runner_auto_runs_ramps_jumps_and_slides() {
    let mut sim = runner_sim();
    sim.set_input(ACTION_LEFT);
    for _ in 0..30 {
        sim.step();
    }
    let hero = sim.entities()[0];
    assert!(
        hero.x > 120.0,
        "auto-runs right ignoring left input: {}",
        hero.x
    );
    let speed_early = hero.vx;
    assert!(
        speed_early > 240.0 && speed_early < 280.0,
        "base speed: {speed_early}"
    );
    for _ in 0..240 {
        sim.step();
    }
    let hero = sim.entities()[0];
    assert!(
        hero.vx > speed_early + 10.0,
        "speed ramps up: {} -> {}",
        speed_early,
        hero.vx
    );

    // Jump.
    let y_before = hero.y;
    sim.set_input(ACTION_JUMP);
    sim.step();
    sim.set_input(0);
    for _ in 0..12 {
        sim.step();
    }
    let hero = sim.entities()[0];
    assert!(
        hero.y < y_before - 20.0,
        "jump lifts the runner: {} -> {}",
        y_before,
        hero.y
    );
    for _ in 0..90 {
        sim.step();
    }

    // Slide: collision box halves height while feet stay on the ground.
    let hero = sim.entities()[0];
    let (_, top_before, _, height_before) = sim.effective_bounds(Id(1)).unwrap();
    let bottom_before = top_before + height_before;
    sim.set_input(ACTION_DOWN);
    sim.step();
    let (_, top_slide, _, height_slide) = sim.effective_bounds(Id(1)).unwrap();
    assert!(
        height_slide < height_before,
        "slide box {height_slide} < {height_before}"
    );
    assert!(
        (top_slide + height_slide - bottom_before).abs() < 0.5,
        "feet stay planted"
    );
    for _ in 0..60 {
        sim.step();
    }
    sim.set_input(0);
    sim.step();
    let (_, _, _, height_after) = sim.effective_bounds(Id(1)).unwrap();
    assert!(
        (height_after - height_before).abs() < 0.01,
        "slide ends after slide time"
    );
    let _ = hero;
}

#[test]
fn generated_chunks_are_traversable_over_10k_seeds_and_deterministic() {
    let config = RunnerConfig::default();
    for index in 0..10_000_u64 {
        let difficulty = (index % 101) as f32 / 100.0;
        let seed = index.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5345_4544;
        let chunk = generate_runner_chunk(seed, difficulty, Id(2), "Chunk");
        runner_chunk_reachable(&chunk, &config)
            .unwrap_or_else(|error| panic!("seed {index}: {error}"));
        let mut project = Project::new("Runner");
        project.scenes.push(Scene::new(Id(1), "Scene"));
        project.runner_chunks.push(chunk.clone());
        project.next_id = 3;
        project
            .validate()
            .unwrap_or_else(|error| panic!("seed {index}: {error}"));
        let again = generate_runner_chunk(seed, difficulty, Id(2), "Chunk");
        assert_eq!(chunk, again, "generator deterministic for seed {index}");
    }
}

#[test]
fn overly_wide_gap_is_rejected_by_reachability() {
    let config = RunnerConfig::default();
    let chunk = generate_runner_chunk(7, 0.5, Id(2), "Bad");
    let mut bad = chunk;
    bad.gap_tiles = pixia_ir::RUNNER_MAX_GAP_TILES + 1;
    bad.gap_start = 3;
    bad.width_tiles = 20;
    assert!(runner_chunk_reachable(&bad, &config).is_err());
}
