//! Stage 22 puzzle playtests: solver check on all 10 template levels,
//! playtest solving levels 1–3 through real input with undo/restart, star
//! storage, level select and next-level transitions.
use pixia_physics::{solve_puzzle_path, ACTION_DOWN, ACTION_LEFT, ACTION_RIGHT, ACTION_UP};
use pixia_runtime_wasm::{extract_puzzle_def, RuntimeEngine};

fn puzzle_project() -> pixia_ir::Project {
    pixia_ir::deserialize_project(include_str!("../../../templates/puzzle/project.json"))
        .expect("puzzle template deserializes")
}

fn var(engine: &RuntimeEngine, name: &str) -> f64 {
    let parsed: serde_json::Value = serde_json::from_str(&engine.variables_json()).unwrap();
    parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == name)
        .and_then(|item| item["value"].as_f64())
        .unwrap_or(-1.0)
}

fn widget_id(engine: &RuntimeEngine, name: &str) -> pixia_ir::Id {
    engine
        .data()
        .ui_screens
        .iter()
        .flat_map(|screen| screen.widgets.iter())
        .find(|widget| widget.name == name)
        .unwrap_or_else(|| panic!("missing widget {name}"))
        .id
}

fn tap_input(engine: &mut RuntimeEngine, mask: u32) {
    engine.set_input(mask);
    engine.step();
    engine.set_input(0);
    engine.step();
}

fn moves_for_direction(dx: i32, dy: i32) -> u32 {
    match (dx, dy) {
        (1, 0) => ACTION_RIGHT,
        (-1, 0) => ACTION_LEFT,
        (0, 1) => ACTION_DOWN,
        (0, -1) => ACTION_UP,
        _ => 0,
    }
}

fn solve_current_level(engine: &mut RuntimeEngine) -> Vec<(i32, i32)> {
    let scene_index = engine.active_scene_index();
    let scene = &engine.data().scenes[scene_index];
    let def = extract_puzzle_def(scene).expect("puzzle scene");
    let path = solve_puzzle_path(&def, 200_000).expect("solver finds a solution");
    for (dx, dy) in &path {
        tap_input(engine, moves_for_direction(*dx, *dy));
    }
    path
}

fn settle(engine: &mut RuntimeEngine) {
    for _ in 0..24 {
        engine.set_input(0);
        engine.step();
    }
}

#[test]
fn template_has_10_solvable_levels_with_par_and_cc0_assets() {
    let project = puzzle_project();
    project.validate().unwrap();
    assert_eq!(project.scenes.len(), 10);
    assert!(project
        .assets
        .iter()
        .all(|asset| asset.licence == "CC0-1.0" && !asset.source.is_empty()));
    let (compiled, engine) = RuntimeEngine::compile_and_start(&project, &[], Some(22)).unwrap();
    assert_eq!(compiled.data.scenes.len(), 10);
    let mut previous = 0_u32;
    for (index, scene) in compiled.data.scenes.iter().enumerate() {
        let def = extract_puzzle_def(scene).expect("scene is a puzzle");
        assert!(def.target_count() >= 1, "level {} has targets", index + 1);
        assert_eq!(def.targets.iter().filter(|v| **v).count(), def.blocks.len());
        let shortest = pixia_physics::solve_puzzle(&def, 200_000)
            .unwrap_or_else(|error| panic!("level {} solvable: {error}", index + 1));
        let par = project.scenes[index]
            .entities
            .iter()
            .flat_map(|entity| entity.components.iter())
            .find_map(|component| match component {
                pixia_ir::Component::GridMotor(motor) => Some(motor.par_moves),
                _ => None,
            })
            .unwrap();
        assert!(
            par >= shortest,
            "level {} par {par} >= shortest {shortest}",
            index + 1
        );
        assert!(
            shortest >= previous.saturating_sub(4),
            "difficulty curve stays gentle around level {}",
            index + 1
        );
        previous = shortest;
        let path = solve_puzzle_path(&def, 200_000).unwrap();
        assert_eq!(path.len() as u32, shortest);
    }
    // Level select main menu wires all 10 StartScene buttons.
    let menu = project
        .ui_screens
        .iter()
        .find(|screen| screen.kind == pixia_ir::UiScreenKind::MainMenu)
        .expect("level select screen");
    for (index, scene) in project.scenes.iter().enumerate().take(10) {
        let name = format!("level-{}", index + 1);
        let widget = menu
            .widgets
            .iter()
            .find(|widget| widget.name == name)
            .unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(
            widget.action,
            pixia_ir::UiAction::StartScene { scene: scene.id }
        );
    }
    assert_eq!(engine.active_scene_index(), 0);
    assert!(!engine.goal_reached());
}

#[test]
fn playtest_solves_levels_1_to_3_with_undo_restart_stars_and_next_level() {
    let project = puzzle_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(2200)).unwrap();

    // Level select: StartScene jumps to level 2 and starts playing.
    let level2 = widget_id(&engine, "level-2");
    assert_eq!(engine.ui_action(level2), 7, "level select starts scene 2");
    assert_eq!(engine.active_scene_index(), 1);

    // Jump back to level 1 through the level select widget.
    let level1 = widget_id(&engine, "level-1");
    assert_eq!(engine.ui_action(level1), 7);
    assert_eq!(engine.active_scene_index(), 0);

    // Play levels 1..=3 and verify stars, per-level storage and NextLevel.
    for level_index in 0..3 {
        assert_eq!(engine.active_scene_index(), level_index);
        engine.set_input(0);
        engine.step();
        assert!(!engine.goal_reached());
        let path = solve_current_level(&mut engine);
        assert!(!path.is_empty());
        settle(&mut engine);
        assert!(
            engine.goal_reached(),
            "level {} win detected after animation settle",
            level_index + 1
        );
        let stars = var(&engine, "stars");
        let stored = var(&engine, &format!("s{}", level_index + 1));
        assert!((1.0..=3.0).contains(&stars), "stars awarded: {stars}");
        assert_eq!(stored, stars, "per-level star variable persisted");
        assert_eq!(var(&engine, "moves"), path.len() as f64);

        if level_index == 0 {
            // Undo widget rewinds last move and clears win state.
            let undo = widget_id(&engine, "undo");
            assert_eq!(engine.ui_action(undo), 1);
            assert!(!engine.goal_reached());
            assert_eq!(var(&engine, "moves"), path.len() as f64 - 1.0);
            // Redo the last move to win again.
            let (dx, dy) = *path.last().unwrap();
            tap_input(&mut engine, moves_for_direction(dx, dy));
            settle(&mut engine);
            assert!(engine.goal_reached());
            // Restart clears moves and goal for the current level.
            let restart = widget_id(&engine, "restart");
            assert_eq!(engine.ui_action(restart), 2);
            assert!(!engine.goal_reached());
            assert_eq!(var(&engine, "moves"), 0.0);
            assert_eq!(var(&engine, "stars"), 0.0);
            assert_eq!(var(&engine, "s1"), stored, "best stars survive restart");
            // Solve again then advance with NextLevel.
            solve_current_level(&mut engine);
            settle(&mut engine);
            assert!(engine.goal_reached());
        }
        let next = widget_id(&engine, "next-level");
        assert_eq!(engine.ui_action(next), 1);
        assert_eq!(engine.active_scene_index(), (level_index + 1) % 10);
        assert!(!engine.goal_reached());
        assert_eq!(var(&engine, "moves"), 0.0);
        assert_eq!(var(&engine, "stars"), 0.0);
    }
}
