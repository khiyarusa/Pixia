//! Stage 25 enemy AI playtests: patrol/chase/flee/guard/shoot/leap presets,
//! spatial-hash perception with line of sight, deterministic boss phase card
//! stacks, difficulty knobs and a 100-enemy tick budget.
use std::time::Instant;

use pixia_commands::starter_project;
use pixia_ir::{
    AiPreset, AiWaypoint, BehaviourAction, BehaviourCard, BehaviourTrigger, Body, BossPattern,
    BossPhase, Component, EnemyAi, Entity, Health, Id, Project, Tag, TileLayerKind, TopDownMotor,
    Transform,
};
use pixia_runtime_wasm::RuntimeEngine;

fn add_entity(project: &mut Project, name: &str, x: f32, y: f32, components: Vec<Component>) -> Id {
    let id = project.allocate_id();
    let mut entity = Entity::new(
        id,
        name,
        Transform {
            x,
            y,
            ..Transform::default()
        },
    );
    entity.components.extend(components);
    entity.components.sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(entity);
    id
}

fn base_project() -> Project {
    let mut project = starter_project("AI Playtest");
    project.scenes[0].size.width = 960;
    project.scenes[0].size.height = 540;
    add_entity(
        &mut project,
        "Hero",
        500.0,
        260.0,
        vec![
            Component::Body(Body::default()),
            Component::TopDownMotor(TopDownMotor::default()),
            Component::Tag(Tag {
                tags: vec!["player".into()],
            }),
        ],
    );
    project
}

fn add_enemy(project: &mut Project, name: &str, x: f32, y: f32, ai: EnemyAi) -> Id {
    add_entity(
        project,
        name,
        x,
        y,
        vec![
            Component::Body(Body::default()),
            Component::TopDownMotor(TopDownMotor::default()),
            Component::EnemyAi(ai),
            Component::Tag(Tag {
                tags: vec!["enemy".into()],
            }),
        ],
    )
}

fn add_projectile(project: &mut Project) -> Id {
    add_entity(
        project,
        "Bolt",
        -200.0,
        -200.0,
        vec![Component::Body(Body {
            width: 8.0,
            height: 8.0,
            offset_x: 0.0,
            offset_y: 0.0,
            ..Body::default()
        })],
    )
}

fn entity_pos(engine: &RuntimeEngine, id: Id) -> (f32, f32) {
    let state = engine.state_floats();
    for o in (0..state.len()).step_by(8) {
        if state[o] as u64 == id.raw() {
            return (state[o + 1], state[o + 2]);
        }
    }
    panic!("entity {id} not in state buffer");
}

fn entity_vel(engine: &RuntimeEngine, id: Id) -> (f32, f32) {
    let state = engine.state_floats();
    for o in (0..state.len()).step_by(8) {
        if state[o] as u64 == id.raw() {
            return (state[o + 3], state[o + 4]);
        }
    }
    panic!("entity {id} not in state buffer");
}

fn patrol_waypoints() -> Vec<AiWaypoint> {
    vec![
        AiWaypoint { x: 260.0, y: 276.0 },
        AiWaypoint { x: 380.0, y: 276.0 },
    ]
}

#[test]
fn patrol_follows_waypoints_then_chases_when_player_is_seen() {
    // Far player: 500 vs enemy 420 with radius 140 -> unseen, patrol between 260 and 380.
    let mut project = base_project();
    let enemy = add_enemy(
        &mut project,
        "Slime",
        380.0,
        260.0,
        EnemyAi {
            preset: AiPreset::Patrol,
            perception_radius: 90.0,
            speed: 90.0,
            waypoints: patrol_waypoints(),
            ..EnemyAi::default()
        },
    );
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
    assert_eq!(engine.ai_count(), 1);
    let start = entity_pos(&engine, enemy).0;
    for _ in 0..30 {
        engine.step();
    }
    let patrolled = entity_pos(&engine, enemy).0;
    assert!(
        patrolled < start - 20.0,
        "patrol walks toward first waypoint: {start} -> {patrolled}"
    );
    assert!((255.0..=385.0).contains(&patrolled));

    // Near player: enemy at 300, player at 500 is too far? Move enemy near via new project.
    let mut near = base_project();
    let hero = near.scenes[0].entities[0].id;
    let chaser = add_enemy(
        &mut near,
        "Slime",
        420.0,
        260.0,
        EnemyAi {
            preset: AiPreset::Patrol,
            perception_radius: 180.0,
            speed: 110.0,
            waypoints: patrol_waypoints(),
            ..EnemyAi::default()
        },
    );
    // Put the player within perception radius on the right.
    near.scenes[0].entities[0]
        .components
        .iter_mut()
        .find_map(|component| {
            if let Component::Transform(transform) = component {
                transform.x = 540.0;
                Some(())
            } else {
                None
            }
        })
        .unwrap();
    near.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&near, &[], Some(7)).unwrap();
    let (px0, _) = entity_pos(&engine, chaser);
    for _ in 0..30 {
        engine.step();
    }
    let (px1, _) = entity_pos(&engine, chaser);
    assert!(
        px1 > px0 + 15.0,
        "seen player triggers chase ({px0} -> {px1}); hero {hero}"
    );
    let _ = hero;
}

#[test]
fn chase_flee_guard_and_leap_move_deterministically() {
    let run = |preset: AiPreset, ex: f32| -> (f32, f32, f32, f32, u64, u32) {
        let mut project = base_project();
        let enemy = add_enemy(
            &mut project,
            "Brain",
            ex,
            260.0,
            EnemyAi {
                preset,
                perception_radius: 220.0,
                speed: 120.0,
                ..EnemyAi::default()
            },
        );
        project.validate().unwrap();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(42)).unwrap();
        let (x0, y0) = entity_pos(&engine, enemy);
        for _ in 0..30 {
            engine.step();
        }
        let (x1, y1) = entity_pos(&engine, enemy);
        (x0, y0, x1, y1, engine.tick_hash() as u64, engine.ai_count())
    };

    // Hero at 500. Chase starts left of hero and moves right.
    let (c0, _, c1, _, hash_a, count) = run(AiPreset::Chase, 360.0);
    assert!(c1 > c0 + 25.0, "chase approaches player ({c0} -> {c1})");
    assert_eq!(count, 1);
    let replay = run(AiPreset::Chase, 360.0);
    assert_eq!(hash_a, replay.4, "chase replay hash deterministic");
    assert_eq!((c1 - c0).to_bits(), (replay.2 - replay.0).to_bits());

    // Flee starts right of hero and moves further right.
    let (f0, _, f1, _, _, _) = run(AiPreset::Flee, 560.0);
    assert!(f1 > f0 + 25.0, "flee retreats from player ({f0} -> {f1})");

    // Guard starts inside radius and steps toward player, then returns home when far away.
    let mut project = base_project();
    let guard = add_enemy(
        &mut project,
        "Guard",
        360.0,
        260.0,
        EnemyAi {
            preset: AiPreset::Guard,
            perception_radius: 200.0,
            speed: 100.0,
            ..EnemyAi::default()
        },
    );
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(3)).unwrap();
    for _ in 0..20 {
        engine.step();
    }
    let (gx, _) = entity_pos(&engine, guard);
    assert!(gx > 380.0, "guard chases seen player inside leash ({gx})");

    // Leap bursts toward a visible player faster than normal walk speed.
    let (l0, _, l1, _, _, _) = run(AiPreset::Leap, 360.0);
    let (w0, _, w1, _, _, _) = run(AiPreset::Chase, 360.0);
    assert!(
        (l1 - l0) > (w1 - w0) * 1.5,
        "leap closes distance faster than walking ({} vs {})",
        l1 - l0,
        w1 - w0
    );
}

#[test]
fn line_of_sight_blocks_chase_through_walls_when_enabled() {
    let make = |line_of_sight: bool| {
        let mut project = base_project();
        // Hero at 500; move to 560 and place wall between enemy (400) and hero.
        project.scenes[0].entities[0]
            .components
            .iter_mut()
            .find_map(|component| {
                if let Component::Transform(transform) = component {
                    transform.x = 560.0;
                    Some(())
                } else {
                    None
                }
            })
            .unwrap();
        let wall_layer = project.scenes[0]
            .layers
            .iter_mut()
            .find(|layer| layer.kind == TileLayerKind::Collision)
            .expect("collision layer");
        // Tile size is 32: x=14 covers 448..480, y=8 covers 256..288 (line of sight y=276).
        wall_layer.set_tile(14, 8, 1);
        let enemy = add_enemy(
            &mut project,
            "Sniper",
            400.0,
            260.0,
            EnemyAi {
                preset: AiPreset::Chase,
                perception_radius: 220.0,
                speed: 100.0,
                line_of_sight,
                ..EnemyAi::default()
            },
        );
        project.validate().unwrap();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
        for _ in 0..25 {
            engine.step();
        }
        entity_pos(&engine, enemy).0
    };
    let blocked = make(true);
    let open = make(false);
    assert!(
        (blocked - 400.0).abs() < 1.0,
        "line-of-sight wall stops enemy at 400 (got {blocked})"
    );
    assert!(
        open - blocked > 10.0,
        "without line-of-sight check enemy starts chasing toward wall ({blocked} vs {open})"
    );
}

#[test]
fn shoot_preset_fires_projectile_at_player_on_cooldown() {
    let mut project = base_project();
    let projectile = add_projectile(&mut project);
    let enemy = add_enemy(
        &mut project,
        "Turret",
        300.0,
        260.0,
        EnemyAi {
            preset: AiPreset::Shoot,
            perception_radius: 300.0,
            speed: 60.0,
            attack_range: 320.0,
            attack_cooldown_ticks: 20,
            projectile_speed: 220.0,
            projectile: Some(projectile),
            ..EnemyAi::default()
        },
    );
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(5)).unwrap();
    let (ex, _) = entity_pos(&engine, enemy);
    assert!(ex < 310.0);
    let mut fired = false;
    for _ in 0..12 {
        engine.step();
        let (px, _) = entity_pos(&engine, projectile);
        if px > 0.0 {
            fired = true;
            break;
        }
    }
    assert!(fired, "shoot preset respawns its projectile");
    let (bx0, _) = entity_pos(&engine, projectile);
    for _ in 0..10 {
        engine.step();
    }
    let (bx1, _) = entity_pos(&engine, projectile);
    let (vx, _) = entity_vel(&engine, projectile);
    assert!(bx1 > bx0, "projectile flies toward player ({bx0} -> {bx1})");
    assert!(vx > 150.0, "projectile speed near configured value ({vx})");
}

#[test]
fn boss_phase_stack_switches_on_health_and_cycles_cards() {
    let build = || {
        let mut project = base_project();
        let boss = add_entity(
            &mut project,
            "Warden",
            300.0,
            260.0,
            vec![
                Component::Body(Body::default()),
                Component::TopDownMotor(TopDownMotor::default()),
                Component::Health(Health {
                    max: 100.0,
                    current: 100.0,
                    invincible_time: 0.0,
                }),
                Component::BossPattern(BossPattern {
                    phases: vec![
                        BossPhase {
                            name: "Spit".into(),
                            hp_ratio: 1.0,
                            interval_ticks: 6,
                            cards: vec![
                                BehaviourCard {
                                    trigger: BehaviourTrigger::OnUpdate,
                                    action: BehaviourAction::PlaySound {
                                        clip: "boss-spit".into(),
                                        volume: 0.6,
                                    },
                                },
                                BehaviourCard {
                                    trigger: BehaviourTrigger::OnUpdate,
                                    action: BehaviourAction::PlaySound {
                                        clip: "boss-step".into(),
                                        volume: 0.4,
                                    },
                                },
                            ],
                        },
                        BossPhase {
                            name: "Rage".into(),
                            hp_ratio: 0.5,
                            interval_ticks: 4,
                            cards: vec![BehaviourCard {
                                trigger: BehaviourTrigger::OnUpdate,
                                action: BehaviourAction::PlaySound {
                                    clip: "boss-rage".into(),
                                    volume: 0.9,
                                },
                            }],
                        },
                    ],
                }),
            ],
        );
        project.validate().unwrap();
        let (_compiled, engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(77)).unwrap();
        (engine, boss)
    };

    let (mut engine, boss) = build();
    assert_eq!(engine.first_boss_phase(), 1);
    let mut heard = Vec::new();
    for _ in 0..14 {
        engine.step();
        if engine.sound_serial() > 0 {
            heard.push(engine.last_sound().to_string());
        }
    }
    assert!(
        heard.iter().any(|clip| clip == "boss-spit")
            && heard.iter().any(|clip| clip == "boss-step"),
        "phase 1 cycles both cards in sequence: {heard:?}"
    );
    assert!(engine.damage_entity(boss, 60.0), "damage boss below 50%");
    for _ in 0..3 {
        engine.step();
    }
    assert_eq!(
        engine.first_boss_phase(),
        2,
        "boss enters phase 2 at 40% HP"
    );
    assert_eq!(engine.last_sound(), "boss-rage");

    // Replay produces the same hash and phase.
    let (mut a, boss_a) = build();
    let (mut b, boss_b) = build();
    for _ in 0..40 {
        a.step();
        b.step();
    }
    assert_eq!(a.tick_hash(), b.tick_hash());
    a.damage_entity(boss_a, 75.0);
    b.damage_entity(boss_b, 75.0);
    for _ in 0..10 {
        a.step();
        b.step();
    }
    assert_eq!(a.tick_hash(), b.tick_hash());
    assert_eq!(a.first_boss_phase(), b.first_boss_phase());
    assert_eq!(a.first_boss_phase(), 2);
}

#[test]
fn difficulty_knobs_scale_enemy_speed_per_enemy_and_globally() {
    let distance = |global: f32, enemy_diff: f32| -> f32 {
        let mut project = base_project();
        project.difficulty = global;
        let enemy = add_enemy(
            &mut project,
            "Runner",
            360.0,
            260.0,
            EnemyAi {
                preset: AiPreset::Chase,
                perception_radius: 400.0,
                speed: 60.0,
                difficulty: enemy_diff,
                ..EnemyAi::default()
            },
        );
        project.validate().unwrap();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(11)).unwrap();
        let x0 = entity_pos(&engine, enemy).0;
        for _ in 0..40 {
            engine.step();
        }
        entity_pos(&engine, enemy).0 - x0
    };
    let normal = distance(1.0, 1.0);
    let global_fast = distance(2.0, 1.0);
    let enemy_fast = distance(1.0, 2.0);
    assert!(normal > 10.0, "baseline enemy moves ({normal})");
    assert!(
        global_fast > normal * 1.5,
        "global difficulty doubles chase speed ({normal} -> {global_fast})"
    );
    assert!(
        enemy_fast > normal * 1.5,
        "per-enemy difficulty doubles chase speed ({normal} -> {enemy_fast})"
    );
}

#[test]
fn hundred_enemies_fit_tick_budget_with_spatial_hash_perception() {
    let mut project = base_project();
    for i in 0..100 {
        let col = i % 10;
        let row = i / 10;
        add_enemy(
            &mut project,
            &format!("Unit {i}"),
            80.0 + col as f32 * 80.0,
            60.0 + row as f32 * 44.0,
            EnemyAi {
                preset: match i % 6 {
                    0 => AiPreset::Patrol,
                    1 => AiPreset::Chase,
                    2 => AiPreset::Flee,
                    3 => AiPreset::Guard,
                    4 => AiPreset::Shoot,
                    _ => AiPreset::Leap,
                },
                perception_radius: 220.0,
                speed: 50.0 + (i % 5) as f32 * 4.0,
                ..EnemyAi::default()
            },
        );
    }
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(100)).unwrap();
    assert_eq!(engine.ai_count(), 100);
    let start = Instant::now();
    for _ in 0..600 {
        engine.step();
    }
    let elapsed = start.elapsed();
    let per_tick_ms = elapsed.as_secs_f64() * 1000.0 / 600.0;
    assert!(
        per_tick_ms < 4.0,
        "100 enemies exceed tick budget: {per_tick_ms:.3} ms/tick (debug)"
    );
}
