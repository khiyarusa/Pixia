//! Stage 46 local multiplayer tests: two deterministic input streams, replay
//! format v2, arena scoring/win, shared-screen camera framing math.
use pixia_commands::arena_template;
use pixia_ir::Id;
use pixia_physics::{ACTION_DOWN, ACTION_LEFT, ACTION_RIGHT, ACTION_UP};
use pixia_runtime_wasm::{frame_two_players, ReplayV2, RuntimeEngine};

fn entity_xy(engine: &RuntimeEngine, id: Id) -> (f32, f32) {
    let state = engine.state_floats();
    for o in (0..state.len()).step_by(8) {
        if state[o] as u64 == id.raw() {
            return (state[o + 1], state[o + 2]);
        }
    }
    panic!("entity {id} missing from state");
}

#[test]
fn dual_input_streams_are_independent_deterministic_and_replay_v2_roundtrips() {
    let project = arena_template("Versus Arena").unwrap();
    project.validate().unwrap();
    assert_eq!(project.name, "Versus Arena");
    let p1 = project.scenes[0]
        .entities
        .iter()
        .find(|e| e.name == "Player 1")
        .map(|e| e.id)
        .unwrap();
    let p2 = project.scenes[0]
        .entities
        .iter()
        .find(|e| e.name == "Player 2")
        .map(|e| e.id)
        .unwrap();
    let (_c, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(46)).unwrap();
    engine.start_replay_v2();
    let (p1_x0, _) = entity_xy(&engine, p1);
    let (p2_x0, _) = entity_xy(&engine, p2);
    for _ in 0..40 {
        engine.set_input(ACTION_RIGHT);
        engine.set_input_p2(ACTION_LEFT);
        engine.step();
    }
    let (p1_x1, _) = entity_xy(&engine, p1);
    let (p2_x1, _) = entity_xy(&engine, p2);
    assert!(
        p1_x1 > p1_x0 + 20.0,
        "P1 moved right with stream 1 ({p1_x0} -> {p1_x1})"
    );
    assert!(
        p2_x1 < p2_x0 - 20.0,
        "P2 moved left with stream 2 ({p2_x0} -> {p2_x1})"
    );
    let hash = engine.tick_hash();
    let state: Vec<u32> = engine.state_floats().iter().map(|v| v.to_bits()).collect();
    let json = engine.replay_v2_json();
    let replay: ReplayV2 = serde_json::from_str(&json).unwrap();
    assert_eq!(replay.format_version, 2);
    assert_eq!(replay.seed, 46);
    assert_eq!(replay.tick_hz, 60);
    assert_eq!(replay.inputs.len(), 40);
    assert!(replay
        .inputs
        .iter()
        .all(|pair| pair[0] == ACTION_RIGHT && pair[1] == ACTION_LEFT));
    // Fresh engine replays both streams identically.
    let (_c2, mut replay_engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(46)).unwrap();
    for pair in &replay.inputs {
        replay_engine.set_input(pair[0]);
        replay_engine.set_input_p2(pair[1]);
        replay_engine.step();
    }
    assert_eq!(
        replay_engine.tick_hash(),
        hash,
        "replay v2 hash matches recording"
    );
    let replay_state: Vec<u32> = replay_engine
        .state_floats()
        .iter()
        .map(|v| v.to_bits())
        .collect();
    assert_eq!(replay_state, state, "replay v2 state matches bit-for-bit");
}

#[test]
fn two_player_arena_round_completes_scores_recorded_and_shared_camera_frames_both() {
    let project = arena_template("Versus Arena").unwrap();
    let p1 = project.scenes[0]
        .entities
        .iter()
        .find(|e| e.name == "Player 1")
        .map(|e| e.id)
        .unwrap();
    let p2 = project.scenes[0]
        .entities
        .iter()
        .find(|e| e.name == "Player 2")
        .map(|e| e.id)
        .unwrap();
    let p1_idx = project
        .variables
        .iter()
        .position(|v| v.name == "p1_score")
        .unwrap();
    let p2_idx = project
        .variables
        .iter()
        .position(|v| v.name == "p2_score")
        .unwrap();
    let (_c, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
    fn steer(pos: (f32, f32), target: (f32, f32)) -> u32 {
        let mut input = 0;
        if target.0 > pos.0 + 4.0 {
            input |= ACTION_RIGHT;
        } else if target.0 < pos.0 - 4.0 {
            input |= ACTION_LEFT;
        }
        if target.1 > pos.1 + 4.0 {
            input |= ACTION_DOWN;
        } else if target.1 < pos.1 - 4.0 {
            input |= ACTION_UP;
        }
        input
    }
    for _ in 0..900 {
        let p1pos = entity_xy(&engine, p1);
        let p2pos = entity_xy(&engine, p2);
        let p1_input = steer(p1pos, (480.0, 60.0));
        let p2_target = if engine.variable_value(p2_idx) < 1.0 {
            (360.0, 390.0)
        } else {
            (480.0, 60.0)
        };
        let p2_input = steer(p2pos, p2_target);
        engine.set_input(p1_input);
        engine.set_input_p2(p2_input);
        engine.step();
        if engine.goal_reached() {
            break;
        }
    }
    let p1_score = engine.variable_value(p1_idx);
    let p2_score = engine.variable_value(p2_idx);
    let (p1x, p1y) = entity_xy(&engine, p1);
    let (p2x, p2y) = entity_xy(&engine, p2);
    assert!(
        engine.goal_reached(),
        "2P arena round completes at the shared goal (p1 {p1x},{p1y} p2 {p2x},{p2y})"
    );
    assert!(
        p1_score + p2_score >= 1.0,
        "collecting coins records 2P scores (p1 {p1_score}, p2 {p2_score})"
    );
    // Shared-screen camera must zoom out to keep both players in view.
    let scene = &project.scenes[0];
    let frame = frame_two_players(
        (p1x, p1y),
        (p2x, p2y),
        (960.0, 540.0),
        (scene.size.width as f32, scene.size.height as f32),
        120.0,
    );
    assert!(frame.zoom >= 0.25 && frame.zoom <= 2.0);
    assert!(frame.center_x >= 0.0 && frame.center_x <= 960.0);
    assert!(frame.center_y >= 0.0 && frame.center_y <= 540.0);
    // Pure framing math cases: close players zoom in (max 2), far apart zoom out.
    let close = frame_two_players(
        (400.0, 200.0),
        (420.0, 210.0),
        (960.0, 540.0),
        (960.0, 540.0),
        50.0,
    );
    assert!((close.zoom - 2.0).abs() < 0.001);
    assert!((close.center_x - 410.0).abs() < 0.5 && (close.center_y - 205.0).abs() < 0.5);
    let far = frame_two_players(
        (0.0, 0.0),
        (3000.0, 2000.0),
        (960.0, 540.0),
        (3000.0, 2000.0),
        100.0,
    );
    assert!((far.zoom - 0.25).abs() < 0.001);
    let mid = frame_two_players(
        (100.0, 100.0),
        (500.0, 300.0),
        (960.0, 540.0),
        (960.0, 540.0),
        100.0,
    );
    assert!(
        (mid.zoom - 1.35).abs() < 0.01,
        "zoom fits both players ({})",
        mid.zoom
    );
    assert!((mid.center_x - 300.0).abs() < 0.5 && (mid.center_y - 200.0).abs() < 0.5);
    // Deterministic replay of the full arena round.
    let (_c1, mut a) = RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
    let (_c2, mut b) = RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
    a.start_replay_v2();
    for tick in 0..180 {
        let p1_input = if tick < 120 {
            ACTION_RIGHT | ACTION_UP
        } else {
            ACTION_UP
        };
        let p2_input = ACTION_LEFT | ACTION_DOWN;
        a.set_input(p1_input);
        a.set_input_p2(p2_input);
        a.step();
    }
    let json = a.replay_v2_json();
    let parsed: ReplayV2 = serde_json::from_str(&json).unwrap();
    for pair in &parsed.inputs {
        b.set_input(pair[0]);
        b.set_input_p2(pair[1]);
        b.step();
    }
    assert_eq!(a.tick_hash(), b.tick_hash());
    assert_eq!(
        a.state_floats()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        b.state_floats()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    );
}
