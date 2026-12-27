//! Stage 20 top-down physics playtests: 8-direction normalised movement,
//! separate aim, pushable blocks, trigger zones and shared collision core.
use pixia_ir::Id;
use pixia_physics::{
    BodyConfig, SimBodyKind, SimEntity, SimEventKind, Simulation, TopDownConfig, ACTION_DOWN,
    ACTION_RIGHT, ACTION_UP,
};

fn topdown_player(x: f32, y: f32) -> SimEntity {
    SimEntity::new(Id(1), x, y, 0.0, 1.0, 1.0)
        .with_body(BodyConfig::default())
        .with_topdown(TopDownConfig::default())
        .as_player()
}

#[test]
fn eight_direction_speed_is_normalised_and_aim_is_separate() {
    let mut sim = Simulation::new(800.0, 600.0, vec![topdown_player(100.0, 100.0)], 7);
    sim.set_input(ACTION_RIGHT);
    for _ in 0..40 {
        sim.step();
    }
    let hero = sim.entities()[0];
    assert!((hero.vx - 190.0).abs() < 1.0, "vx={}", hero.vx);
    assert!(
        hero.vy.abs() < 0.001,
        "no gravity in top-down: vy={}",
        hero.vy
    );
    let (ax, ay) = sim.aim_of(Id(1)).unwrap();
    assert!((ax - 1.0).abs() < 1e-4 && ay.abs() < 1e-4);

    sim.set_input(ACTION_RIGHT | ACTION_DOWN);
    for _ in 0..50 {
        sim.step();
    }
    let hero = sim.entities()[0];
    let speed = (hero.vx * hero.vx + hero.vy * hero.vy).sqrt();
    assert!((speed - 190.0).abs() < 2.0, "diagonal speed={speed}");
    let (ax, ay) = sim.aim_of(Id(1)).unwrap();
    assert!((ax - 0.70710677).abs() < 1e-3 && (ay - 0.70710677).abs() < 1e-3);
    assert!(hero.x > 100.0 && hero.y > 100.0 && sim.is_top_down());
}

#[test]
fn pushable_dynamic_block_moves_and_stops_at_walls() {
    let block = SimEntity::new(Id(2), 200.0, 240.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
        kind: SimBodyKind::Dynamic,
        width: 32.0,
        height: 32.0,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: 1,
        mask: u32::MAX,
        trigger: false,
    });
    let mut sim = Simulation::new(800.0, 600.0, vec![topdown_player(100.0, 240.0), block], 9);
    sim.set_input(ACTION_RIGHT);
    for _ in 0..120 {
        sim.step();
    }
    let entities = sim.entities();
    assert!(
        entities[1].x > 210.0,
        "crate should be pushed: {}",
        entities[1].x
    );
    assert!(
        entities[0].x > 120.0,
        "player follows the crate: {}",
        entities[0].x
    );
    assert!(entities[0].x + 32.0 <= entities[1].x + 1.0);

    // Same push against a solid tile wall: the crate stops and the player waits.
    let mut map = pixia_physics::TileMapCollision::new(800, 600, 32);
    for y in 0..19 {
        map.set_cell(10, y, pixia_physics::TILE_SOLID, 0.0);
    }
    let block = SimEntity::new(Id(2), 260.0, 240.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
        kind: SimBodyKind::Dynamic,
        width: 32.0,
        height: 32.0,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: 1,
        mask: u32::MAX,
        trigger: false,
    });
    let mut sim = Simulation::new_with_tiles(
        800.0,
        600.0,
        vec![topdown_player(180.0, 240.0), block],
        9,
        map,
    );
    sim.set_input(ACTION_RIGHT);
    for _ in 0..180 {
        sim.step();
    }
    let entities = sim.entities();
    assert!(
        entities[1].x <= 288.01,
        "crate stops before wall: {}",
        entities[1].x
    );
    assert!(entities[0].x + 32.0 <= entities[1].x + 1.0);
}

#[test]
fn topdown_trigger_zone_emits_enter_and_exit_in_same_core() {
    let trigger = SimEntity::new(Id(2), 200.0, 100.0, 0.0, 1.0, 1.0).with_body(BodyConfig {
        kind: SimBodyKind::Static,
        width: 32.0,
        height: 32.0,
        offset_x: 0.0,
        offset_y: 0.0,
        layer: 16,
        mask: u32::MAX,
        trigger: true,
    });
    let mut sim = Simulation::new(800.0, 600.0, vec![topdown_player(100.0, 100.0), trigger], 3);
    sim.set_input(ACTION_RIGHT);
    let mut entered = false;
    for _ in 0..80 {
        sim.step();
        if sim
            .events()
            .iter()
            .any(|event| event.kind == SimEventKind::TriggerEnter)
        {
            entered = true;
            break;
        }
    }
    assert!(entered, "player crosses the trigger zone");
    sim.set_input(ACTION_UP);
    let mut exited = false;
    for _ in 0..120 {
        sim.step();
        if sim
            .events()
            .iter()
            .any(|event| event.kind == SimEventKind::TriggerExit)
        {
            exited = true;
            break;
        }
    }
    assert!(exited, "leaving the zone emits TriggerExit");
}
