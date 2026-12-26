//! Automated playtest of the committed stage 07 sample platformer: the Rust
//! WASM simulation core drives the same scripted input stream Playwright uses.
use pixia_ir::deserialize_project;
use pixia_physics::{ACTION_JUMP, ACTION_RIGHT};
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    let text = include_str!("../../../templates/platformer/project.json");
    deserialize_project(text).expect("template project deserializes")
}

#[test]
fn scripted_inputs_finish_level_one_with_at_least_five_coins() {
    let project = template_project();
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    let mut reached_level_two = false;
    for tick in 0..3600u32 {
        // Run right with a small jump every 36 ticks (0.6s) to clear spikes.
        let jump = tick % 36 < 4;
        let mut mask = ACTION_RIGHT;
        if jump {
            mask |= ACTION_JUMP;
        }
        engine.set_input(mask);
        engine.step();
        if engine.active_scene_index() == 1 {
            reached_level_two = true;
            break;
        }
    }
    assert!(reached_level_two, "hero should reach level 2 within 60s");
    assert!(
        engine.variable_value(0) >= 5.0,
        "hero should collect at least 5 coins (got {})",
        engine.variable_value(0)
    );
}

#[test]
fn scripted_inputs_finish_level_two_and_reach_win() {
    let project = template_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    for tick in 0..3600u32 {
        let jump = tick % 36 < 4;
        let mut mask = ACTION_RIGHT;
        if jump {
            mask |= ACTION_JUMP;
        }
        engine.set_input(mask);
        engine.step();
        if engine.goal_reached() {
            break;
        }
    }
    assert!(engine.goal_reached(), "hero should reach the level 2 goal");
    assert!(engine.variable_value(0) >= 5.0);
}

#[test]
fn patrolling_slime_moves_turns_at_platform_edges_and_hero_has_three_hearts() {
    let project = template_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(engine.player_max_health(), 3.0);
    assert_eq!(engine.player_health(), 3.0);
    // Scene entity order: Hero, 7 coins, Slime, Checkpoint, Goal.
    let slime_offset = 8 * 8;
    let spawn_x = engine.state_floats()[slime_offset + 1];
    let mut min_x = spawn_x;
    let mut max_x = spawn_x;
    for _ in 0..900 {
        engine.set_input(0);
        engine.step();
        let x = engine.state_floats()[slime_offset + 1];
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    let final_x = engine.state_floats()[slime_offset + 1];
    assert!(
        (max_x - min_x) > 40.0,
        "slime should patrol back and forth (range {min_x}..{max_x})"
    );
    assert!(
        final_x > 760.0 && final_x < 900.0,
        "slime should stay on its platform, ended at {final_x}"
    );
}
