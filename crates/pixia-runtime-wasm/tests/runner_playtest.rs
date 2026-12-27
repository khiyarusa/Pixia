//! Stage 21 runner playtests: 60s bot run, score increases, near-miss bonus,
//! death + clean restart, deterministic hashes.
use pixia_physics::{ACTION_DOWN, ACTION_JUMP};
use pixia_runtime_wasm::RuntimeEngine;

fn runner_project() -> pixia_ir::Project {
    pixia_ir::deserialize_project(include_str!("../../../templates/runner/project.json"))
        .expect("runner template deserializes")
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

fn entity_index(engine: &RuntimeEngine, name: &str) -> Option<usize> {
    engine.data().scenes[0]
        .entities
        .iter()
        .position(|entity| entity.name == name)
}

fn state_of(engine: &RuntimeEngine, index: usize) -> (f32, f32, f32, f32) {
    let state = engine.state_floats();
    let o = index * 8;
    (state[o + 1], state[o + 2], state[o + 3], state[o + 4])
}

fn bot_input(engine: &mut RuntimeEngine) -> u32 {
    let hero_idx = match entity_index(engine, "Runner Hero") {
        Some(index) => index,
        None => return 0,
    };
    let (px, py, _, hero_vy) = state_of(engine, hero_idx);
    let state = engine.state_floats();
    let mut next_jump: f32 = f32::INFINITY;
    let mut jump_window: f32 = 70.0;
    let mut next_bar: f32 = f32::INFINITY;
    let mut ground_end = px;
    let mut next_ground_start = f32::INFINITY;
    for index in 0..engine.data().scenes[0].entities.len() {
        let name = &engine.data().scenes[0].entities[index].name;
        let (x, y, _, _) = state_of(engine, index);
        if x < -5000.0 {
            continue;
        }
        if name.starts_with("Ground Segment") {
            let w = state[index * 8 + 6] * 32.0;
            if y > 430.0 && x <= px + 12.0 && x + w > ground_end {
                ground_end = x + w;
            } else if y > 430.0 && x > px + 12.0 && x < next_ground_start {
                next_ground_start = x;
            }
        } else if name.starts_with("Jump Block") {
            let dx = x - px;
            let h = state[index * 8 + 7] * 32.0;
            let window = if h > 40.0 { 100.0 } else { 70.0 };
            if dx > -10.0 && dx < window && dx < next_jump {
                next_jump = dx;
                jump_window = window;
            }
        } else if name.starts_with("Slide Beam") {
            let dx = x - px;
            if dx > -20.0 && dx < next_bar {
                next_bar = dx;
            }
        }
    }
    let grounded_ish = py > 380.0;
    // Slide just before a low beam (also allowed mid-air so landing is safe).
    if next_bar < 50.0 && next_bar > -25.0 {
        return ACTION_DOWN;
    }
    // Hold jump while rising for full arc height; release when descending so
    // the next jump has a clean press edge.
    if py < 406.0 && py > 200.0 {
        return if hero_vy < 0.0 { ACTION_JUMP } else { 0 };
    }
    // Jump before a gap edge or a block.
    let near_gap = next_ground_start > ground_end + 2.0 && ground_end - px < 40.0;
    if (near_gap || (next_jump < jump_window && next_jump > 18.0)) && grounded_ish {
        return ACTION_JUMP;
    }
    0
}

fn run_with_bot(engine: &mut RuntimeEngine, ticks: u64, allow_death: bool) -> u64 {
    let mut alive_ticks = 0;
    for _ in 0..ticks {
        let input = bot_input(engine);
        engine.set_input(input);
        engine.step();
        if engine.player_health() > 0.0 {
            alive_ticks += 1;
        } else if !allow_death {
            break;
        }
    }
    alive_ticks
}

#[test]
fn runner_60s_run_scores_and_near_miss_bonus_then_death_and_clean_restart() {
    let project = runner_project();
    project.validate().unwrap();
    assert_eq!(project.runner_chunks.len(), 8);
    assert!(project
        .assets
        .iter()
        .all(|asset| asset.licence == "CC0-1.0" && !asset.source.is_empty()));
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(424242)).unwrap();
    assert!((var(&engine, "seed") - 424242.0).abs() < 0.5);
    let alive = run_with_bot(&mut engine, 3600, false);
    assert_eq!(
        alive, 3600,
        "bot survives the full 60s run ({} ticks)",
        alive
    );
    let distance = var(&engine, "distance");
    let score = var(&engine, "score");
    let best = var(&engine, "best");
    let bonus = var(&engine, "bonus");
    assert!(distance > 500.0, "distance grows over 60s: {distance}");
    assert!(
        score >= distance,
        "score tracks distance: {score} vs {distance}"
    );
    assert!(
        bonus > 0.0,
        "near-miss bonus awarded for close slides/jumps: {bonus}"
    );
    assert!(
        (best - score).abs() < 0.001,
        "best follows score: {best} vs {score}"
    );
    let best_before = best;

    // Stop the bot: run into the next obstacle or fall until dead.
    let mut died = false;
    for _ in 0..1200 {
        engine.set_input(0);
        engine.step();
        if engine.player_health() <= 0.001 {
            died = true;
            break;
        }
    }
    assert!(died, "unattended runner eventually dies");
    let score_at_death = var(&engine, "score");

    // Press Retry on the lose screen: Restart resets run state, keeps best.
    let retry_id = engine
        .data()
        .ui_screens
        .iter()
        .flat_map(|screen| screen.widgets.iter())
        .find(|widget| widget.name == "retry")
        .expect("lose screen has retry")
        .id;
    assert_eq!(engine.ui_action(retry_id), 2, "retry triggers restart");
    assert!(
        (engine.player_health() - 1.0).abs() < 0.001,
        "health restored"
    );
    assert!(var(&engine, "distance").abs() < 0.001, "distance reset");
    assert!(var(&engine, "score").abs() < 0.001, "score reset");
    assert!(var(&engine, "coins").abs() < 0.001, "coins reset");
    assert!(
        var(&engine, "best") >= best_before.min(score_at_death) - 0.001,
        "best survives restart"
    );
    let alive_after = run_with_bot(&mut engine, 300, false);
    assert_eq!(alive_after, 300, "restarted run is clean and playable");
    assert!(var(&engine, "score") > 0.0, "score grows after restart");
}

fn run_deterministic(seed: u64, ticks: u64) -> (u64, u32, f64, f64) {
    let project = runner_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(seed)).unwrap();
    run_with_bot(&mut engine, ticks, true);
    (
        engine.tick_count(),
        engine.tick_hash(),
        var(&engine, "score"),
        var(&engine, "distance"),
    )
}

#[test]
fn runner_seeded_runs_are_deterministic_and_seed_changes_layout() {
    let first = run_deterministic(424242, 900);
    let second = run_deterministic(424242, 900);
    assert_eq!(first, second, "same seed + inputs => identical hash/score");
    let other = run_deterministic(777, 900);
    assert_ne!(
        first.1, other.1,
        "a different seed produces a different run"
    );
}
