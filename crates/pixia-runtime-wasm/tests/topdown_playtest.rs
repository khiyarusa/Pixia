//! Stage 20 top-down template playtest: explore -> key -> room camera snap ->
//! locked door -> vault enemy/bullet -> treasure goal, deterministic hash.
use pixia_physics::ACTION_RIGHT;
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    pixia_ir::deserialize_project(include_str!("../../../templates/topdown/project.json"))
        .expect("topdown template deserializes")
}

fn keys_value(engine: &RuntimeEngine) -> f64 {
    let parsed: serde_json::Value = serde_json::from_str(&engine.variables_json()).unwrap();
    parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "keys")
        .and_then(|item| item["value"].as_f64())
        .unwrap_or(-1.0)
}

fn run_quest(seed: u64) -> (u64, u32, bool, f64, bool) {
    let project = template_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(seed)).unwrap();
    engine.set_input(ACTION_RIGHT);
    let mut ticks = 0u64;
    let mut saw_key = false;
    let mut transitioned = false;
    let mut room_camera_moved = false;
    while ticks < 900 {
        engine.step();
        ticks += 1;
        if keys_value(&engine) >= 1.0 {
            saw_key = true;
        }
        if engine.active_scene_index() == 0 && engine.camera_x() > 100.0 {
            room_camera_moved = true;
        }
        if engine.active_scene_index() == 1 {
            transitioned = true;
            break;
        }
    }
    engine.set_input(ACTION_RIGHT);
    while ticks < 1500 && !engine.goal_reached() {
        engine.step();
        ticks += 1;
    }
    (
        ticks,
        engine.tick_hash(),
        engine.goal_reached(),
        keys_value(&engine),
        saw_key && transitioned && room_camera_moved,
    )
}

#[test]
fn topdown_template_finishes_quest_with_key_door_enemy_and_treasure() {
    let project = template_project();
    project.validate().unwrap();
    assert_eq!(project.scenes.len(), 2);
    assert_eq!(project.scenes[0].rooms.len(), 2);
    assert!(project.scenes[0].y_sort && project.scenes[0].show_minimap);
    assert!(project.scenes[0].camera.room_mode);
    assert!(project
        .assets
        .iter()
        .all(|asset| asset.licence == "CC0-1.0" && !asset.source.is_empty()));

    let (ticks, hash, goal, keys, traversed) = run_quest(0x544f_5044);
    assert!(
        goal,
        "quest completes: ticks={ticks} hash={hash} keys={keys}"
    );
    assert!(traversed, "collected key, crossed room camera, opened door");
    assert!((keys - 1.0).abs() < 1e-6);
    // Top-down tiles are baked for runtime rendering (floor 5, wall 6, door 7).
    let (_compiled, engine) = RuntimeEngine::compile_and_start(&project, &[], Some(1)).unwrap();
    let baked_tiles: Vec<u16> = engine.data().tile_assets.iter().map(|t| t.tile).collect();
    assert!(
        baked_tiles.contains(&5) && baked_tiles.contains(&6) && baked_tiles.contains(&7),
        "top-down tiles baked: {baked_tiles:?}"
    );
    let (ticks2, hash2, goal2, keys2, traversed2) = run_quest(0x544f_5044);
    assert_eq!(
        (ticks, hash, goal, keys, traversed),
        (ticks2, hash2, goal2, keys2, traversed2)
    );
}

#[test]
fn topdown_enemy_actions_chase_wander_and_shoot_use_baked_scene() {
    let project = template_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(11)).unwrap();
    // Scene 1 has a chasing slime; it writes velocity on OnUpdate (observed
    // in the state buffer after the next simulation tick).
    engine.step();
    engine.step();
    let enemy_id = engine.data().scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Slime Scout")
        .expect("scene 1 has a chaser")
        .id;
    let bullet_id = engine.data().scenes[1]
        .entities
        .iter()
        .find(|entity| entity.name == "Bullet")
        .expect("vault has a projectile")
        .id;
    let state = engine.state_floats();
    let mut enemy_velocity = (0.0_f32, 0.0_f32);
    for o in (0..state.len()).step_by(8) {
        if (state[o] as u64) == enemy_id.raw() {
            enemy_velocity = (state[o + 3], state[o + 4]);
        }
    }
    let (vx, vy) = enemy_velocity;
    assert!(
        (vx * vx + vy * vy).sqrt() > 40.0,
        "chaser velocity vx={vx} vy={vy}"
    );

    // Enter the vault (scene 2): the warden's OnStart fires the bullet.
    engine.set_input(ACTION_RIGHT);
    for _ in 0..700 {
        engine.step();
        if engine.active_scene_index() == 1 {
            break;
        }
    }
    assert_eq!(engine.active_scene_index(), 1);
    for _ in 0..10 {
        engine.step();
    }
    let state = engine.state_floats();
    let mut bullet_pos = (0.0_f32, 0.0_f32);
    for o in (0..state.len()).step_by(8) {
        if (state[o] as u64) == bullet_id.raw() {
            bullet_pos = (state[o + 1], state[o + 2]);
        }
    }
    assert!(
        bullet_pos.0 > 0.0 && bullet_pos.1 > 0.0,
        "shoot action spawned the baked bullet: {bullet_pos:?}"
    );
}
