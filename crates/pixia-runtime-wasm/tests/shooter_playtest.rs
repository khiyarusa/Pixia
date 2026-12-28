//! Stage 23 arena-shooter playtests: survive wave 1, boss phase trigger,
//! pooled bullet cap, damage/knockback/i-frames + hit-stop/shake, restart.
use pixia_ir::{Component, Id, Project};
use pixia_runtime_wasm::RuntimeEngine;

fn shooter_project() -> Project {
    pixia_ir::deserialize_project(include_str!("../../../templates/shooter/project.json"))
        .expect("shooter template deserializes")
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

fn tagged_ids(project: &Project, tag: &str) -> Vec<Id> {
    project.scenes[0]
        .entities
        .iter()
        .filter(|entity| {
            entity.components.iter().any(|component| match component {
                Component::Tag(tags) => tags.tags.iter().any(|name| name == tag),
                _ => false,
            })
        })
        .map(|entity| entity.id)
        .collect()
}

fn entity_pos(engine: &RuntimeEngine, id: Id) -> Option<(f32, f32)> {
    let state = engine.state_floats();
    for index in 0..state.len() / 8 {
        let o = index * 8;
        if (state[o].round().max(0.0) as u64) == id.raw() {
            return Some((state[o + 1], state[o + 2]));
        }
    }
    None
}

fn widget_id(engine: &RuntimeEngine, name: &str) -> Id {
    engine
        .data()
        .ui_screens
        .iter()
        .flat_map(|screen| screen.widgets.iter())
        .find(|widget| widget.name == name)
        .unwrap_or_else(|| panic!("missing widget {name}"))
        .id
}

const MOVE_LEFT: u32 = 1;
const MOVE_RIGHT: u32 = 2;
const MOVE_UP: u32 = 4;
const MOVE_DOWN: u32 = 8;

fn bot_tick(engine: &mut RuntimeEngine, player: Id, enemies: &[Id], boss: Option<Id>) -> bool {
    let Some((px, py)) = entity_pos(engine, player) else {
        return false;
    };
    let px = px + 13.0;
    let py = py + 13.0;
    let mut target: Option<(f32, f32, f32)> = None;
    if let Some(boss_id) = boss {
        if let Some((bx, by)) = entity_pos(engine, boss_id) {
            if bx > -500.0 {
                let cx = bx + 32.0;
                let cy = by + 32.0;
                target = Some((cx, cy, 64.0));
            }
        }
    }
    if target.is_none() {
        let mut best = f32::INFINITY;
        for &enemy in enemies {
            let Some((ex, ey)) = entity_pos(engine, enemy) else {
                continue;
            };
            if ex < -500.0 {
                continue;
            }
            let cx = ex + 16.0;
            let cy = ey + 16.0;
            let dist = (cx - px).powi(2) + (cy - py).powi(2);
            if dist < best {
                best = dist;
                target = Some((cx, cy, 30.0));
            }
        }
    }
    if let Some((tx, ty, _)) = target {
        engine.aim_at(tx, ty);
        engine.set_fire(1);
    } else {
        engine.set_fire(0);
    }

    // Dodge incoming enemy bullets (team 2) and active enemies, drift to center.
    let mut avoid_x = 480.0 - px;
    let mut avoid_y = 272.0 - py;
    avoid_x *= 0.2;
    avoid_y *= 0.2;
    for (bx, by, bvx, bvy, team) in engine.shooter_bullets_snapshot() {
        if team != 2 {
            continue;
        }
        let dx = px - bx;
        let dy = py - by;
        let dist = (dx * dx + dy * dy).sqrt();
        let speed = (bvx * bvx + bvy * bvy).sqrt().max(1.0);
        let toward = (dx * bvx + dy * bvy) / speed;
        if dist < 130.0 && toward > 0.0 {
            let weight = (130.0 - dist) / 130.0;
            let perp_x = -bvy / speed;
            let perp_y = bvx / speed;
            let side = if dx * perp_x + dy * perp_y >= 0.0 {
                1.0
            } else {
                -1.0
            };
            avoid_x += (perp_x * side * 1.4 + dx / dist * 0.5) * 160.0 * weight;
            avoid_y += (perp_y * side * 1.4 + dy / dist * 0.5) * 160.0 * weight;
        }
    }
    for &enemy in enemies {
        let Some((ex, ey)) = entity_pos(engine, enemy) else {
            continue;
        };
        if ex < -500.0 {
            continue;
        }
        let dx = px - (ex + 16.0);
        let dy = py - (ey + 16.0);
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        if dist < 120.0 {
            let weight = (120.0 - dist) / 120.0;
            avoid_x += dx / dist * 140.0 * weight;
            avoid_y += dy / dist * 140.0 * weight;
        }
    }
    let mut mask = 0;
    if avoid_x < -12.0 {
        mask |= MOVE_LEFT;
    } else if avoid_x > 12.0 {
        mask |= MOVE_RIGHT;
    }
    if avoid_y < -12.0 {
        mask |= MOVE_UP;
    } else if avoid_y > 12.0 {
        mask |= MOVE_DOWN;
    }
    engine.set_input(mask);
    engine.step();
    engine.shooter_bullet_count() <= 64
}

#[test]
fn playtest_survives_wave_one_triggers_boss_phase_two_and_wins() {
    let project = shooter_project();
    project.validate().unwrap();
    assert_eq!(project.shooter_waves.len(), 3);
    assert!(project.shooter_boss.is_some());
    let player = tagged_ids(&project, "shooterPlayer")[0];
    let enemies = tagged_ids(&project, "shooterEnemy");
    let boss = tagged_ids(&project, "shooterBoss").first().copied();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(2300)).unwrap();
    assert_eq!(engine.player_health(), 5.0);
    assert_eq!(var(&engine, "wave"), 0.0);
    assert_eq!(var(&engine, "boss_phase"), 0.0);

    let mut wave_one_cleared = false;
    let mut boss_phase_one = false;
    let mut boss_phase_two = false;
    let mut won = false;
    let mut ticks = 0_u64;
    let max_ticks = 30_000;
    while ticks < max_ticks && !won {
        let ok = bot_tick(&mut engine, player, &enemies, boss);
        assert!(ok, "bullet pool stays within its fixed 64 bullet cap");
        ticks += 1;
        if !wave_one_cleared && engine.shooter_wave() >= 1 && var(&engine, "wave") >= 2.0 {
            wave_one_cleared = true;
            assert!(
                engine.player_health() > 0.0,
                "player survives wave 1 (hp {})",
                engine.player_health()
            );
            assert!(var(&engine, "score") >= 60.0);
        }
        if !boss_phase_one && engine.shooter_boss_phase() == 1 {
            boss_phase_one = true;
        }
        if boss_phase_one && !boss_phase_two && engine.shooter_boss_phase() == 2 {
            boss_phase_two = true;
            assert_eq!(var(&engine, "boss_phase"), 2.0);
            let saw_phase_two_juice = engine.shooter_hit_stop() > 0
                || engine.camera_shake_x().abs() > 0.01
                || engine.camera_shake_y().abs() > 0.01;
            assert!(saw_phase_two_juice, "boss phase 2 triggers hit-stop/shake");
        }
        if engine.goal_reached() {
            won = true;
        }
        if engine.player_health() <= 0.0 {
            break;
        }
    }
    assert!(
        wave_one_cleared,
        "bot survives and clears wave 1 by tick {ticks} (wave {}, hp {}, score {})",
        engine.shooter_wave(),
        engine.player_health(),
        var(&engine, "score")
    );
    assert!(boss_phase_one, "boss becomes active");
    assert!(boss_phase_two, "boss phase 2 triggers");
    assert!(won, "bot defeats the boss and wins by tick {ticks}");
    assert!(var(&engine, "score") >= 300.0);
    assert!(var(&engine, "boss_phase") >= 2.0);
}

#[test]
fn player_damage_has_knockback_iframes_and_restart_resets() {
    let project = shooter_project();
    let player = tagged_ids(&project, "shooterPlayer")[0];
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(2301)).unwrap();
    let mut hp_prev = engine.player_health();
    let mut drop_ticks: Vec<u64> = Vec::new();
    let mut knockback_seen = false;
    let mut hit_stop_seen = false;
    let mut shake_seen = false;
    let mut first_pos: Option<(f32, f32)> = None;
    let max_ticks = 4000;
    for tick in 0..max_ticks {
        engine.set_input(0);
        engine.set_fire(0);
        engine.step();
        let hp = engine.player_health();
        if engine.shooter_hit_stop() > 0 {
            hit_stop_seen = true;
        }
        if engine.camera_shake_x().abs() + engine.camera_shake_y().abs() > 0.01 {
            shake_seen = true;
        }
        if hp < hp_prev - 0.001 {
            drop_ticks.push(tick);
            if first_pos.is_none() {
                first_pos = entity_pos(&engine, player);
            }
            hp_prev = hp;
        }
        if !knockback_seen {
            if let (Some(start), Some((x, y))) = (first_pos, entity_pos(&engine, player)) {
                if (x - start.0).abs() + (y - start.1).abs() > 1.0 {
                    knockback_seen = true;
                }
            }
        }
        if hp <= 0.0 {
            break;
        }
    }
    assert!(
        drop_ticks.len() >= 2,
        "standing still takes repeated damage: {drop_ticks:?}"
    );
    for pair in drop_ticks.windows(2) {
        assert!(
            pair[1] - pair[0] >= 40,
            "i-frames prevent damage within 45 ticks: {drop_ticks:?}"
        );
    }
    assert!(knockback_seen, "player is knocked back when hit");
    assert!(hit_stop_seen, "hits trigger hit-stop");
    assert!(shake_seen, "hits trigger camera shake");
    assert_eq!(engine.player_health(), 0.0, "unattended player goes down");

    // Retry (Restart) resets health, score, wave and boss state cleanly.
    let retry = widget_id(&engine, "retry");
    assert_eq!(engine.ui_action(retry), 2);
    assert_eq!(engine.player_health(), 5.0);
    assert_eq!(var(&engine, "wave"), 0.0);
    assert_eq!(var(&engine, "score"), 0.0);
    assert_eq!(var(&engine, "boss_phase"), 0.0);
    assert_eq!(engine.shooter_bullet_count(), 0);
    assert_eq!(engine.shooter_wave(), 0);
}
