//! Stage 25 command contract tests: typed enemy brain / waypoint / boss phase
//! edits and global difficulty with inverse, undo/redo and validation.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, AiPreset, AiWaypoint, BehaviourAction, BehaviourCard,
    BehaviourTrigger, BossPattern, BossPhase, Component, EnemyAi, Id,
};

fn enemy_bus() -> (CommandBus, Id) {
    let mut bus = CommandBus::new(starter_project("Command AI")).unwrap();
    let scene = bus.project().scenes[0].id;
    bus.execute_one(
        Actor::User,
        Command::create_entity(bus.project(), scene, "Slime", 120.0, 200.0),
    )
    .unwrap();
    let entity = bus.project().scenes[0].entities.last().unwrap().id;
    (bus, entity)
}

#[test]
fn set_enemy_ai_round_trips_through_undo_redo_with_events() {
    let (mut bus, entity) = enemy_bus();
    bus.execute_one(
        Actor::User,
        Command::AddComponent {
            entity,
            component: Component::EnemyAi(EnemyAi::default()),
        },
    )
    .unwrap();
    let before = bus.project().clone();
    let tuned = EnemyAi {
        preset: AiPreset::Shoot,
        perception_radius: 260.0,
        speed: 84.0,
        difficulty: 1.5,
        attack_range: 220.0,
        attack_cooldown_ticks: 30,
        projectile_speed: 300.0,
        line_of_sight: false,
        projectile: None,
        waypoints: vec![AiWaypoint { x: 40.0, y: 60.0 }],
    };
    let transaction = bus
        .execute_one(
            Actor::User,
            Command::SetEnemyAi {
                entity,
                ai: tuned.clone(),
            },
        )
        .unwrap();
    assert!(!transaction.label_fa.is_empty());
    assert!(transaction.label_en.contains("enemy"));
    assert!(transaction.events.iter().any(|event| {
        event.entity_id == Some(entity) && event.field.as_deref() == Some("enemyAi")
    }));
    let after = bus.project().clone();
    let Some(Component::EnemyAi(ai)) = after.scenes[0]
        .entities
        .last()
        .unwrap()
        .components
        .iter()
        .find(|component| matches!(component, Component::EnemyAi(_)))
    else {
        panic!("enemyAi missing");
    };
    assert_eq!(*ai, tuned);

    // Undo restores byte-identical IR, redo re-applies.
    assert!(bus.undo().unwrap().is_some());
    assert_eq!(bus.project(), &before);
    assert!(bus.redo().unwrap().is_some());
    assert_eq!(bus.project(), &after);

    // Same value is a NoChange error and invalid tuning fails validation.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetEnemyAi {
                entity,
                ai: tuned.clone()
            }
        )
        .is_err());
    let mut bad = tuned.clone();
    bad.perception_radius = 99999.0;
    assert!(bus
        .execute_one(Actor::User, Command::SetEnemyAi { entity, ai: bad })
        .is_err());
    assert_eq!(bus.project(), &after);
}

#[test]
fn waypoint_and_boss_pattern_commands_undo_and_reject_bad_input() {
    let (mut bus, entity) = enemy_bus();
    bus.execute_one(
        Actor::User,
        Command::AddComponent {
            entity,
            component: Component::EnemyAi(EnemyAi::default()),
        },
    )
    .unwrap();
    bus.execute_one(
        Actor::User,
        Command::AddComponent {
            entity,
            component: Component::BossPattern(BossPattern::default()),
        },
    )
    .unwrap();

    let waypoints = vec![
        AiWaypoint { x: 100.0, y: 200.0 },
        AiWaypoint { x: 260.0, y: 200.0 },
    ];
    let before_waypoints = bus.project().clone();
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetAiWaypoints {
                entity,
                waypoints: waypoints.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("enemyAi.waypoints")));
    let Some(Component::EnemyAi(ai)) = bus.project().scenes[0]
        .entities
        .last()
        .unwrap()
        .components
        .iter()
        .find(|component| matches!(component, Component::EnemyAi(_)))
    else {
        panic!("enemyAi missing");
    };
    assert_eq!(ai.waypoints, waypoints);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_waypoints);
    bus.redo().unwrap();
    // Too many waypoints is rejected by IR validation before commit.
    let mut too_many = waypoints.clone();
    for i in 0..15 {
        too_many.push(AiWaypoint {
            x: i as f32,
            y: 0.0,
        });
    }
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetAiWaypoints {
                entity,
                waypoints: too_many,
            },
        )
        .is_err());

    let phases = vec![
        BossPhase {
            name: "Phase 1".into(),
            hp_ratio: 1.0,
            interval_ticks: 40,
            cards: vec![BehaviourCard {
                trigger: BehaviourTrigger::OnUpdate,
                action: BehaviourAction::PlaySound {
                    clip: "boss-roar".into(),
                    volume: 0.7,
                },
            }],
        },
        BossPhase {
            name: "Phase 2".into(),
            hp_ratio: 0.5,
            interval_ticks: 20,
            cards: vec![BehaviourCard {
                trigger: BehaviourTrigger::OnUpdate,
                action: BehaviourAction::Wait { seconds: 0.2 },
            }],
        },
    ];
    let before_boss = bus.project().clone();
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetBossPattern {
                entity,
                phases: phases.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("bossPattern.phases")));
    // Serialize/deserialize keeps the boss stack and validates schema v13.
    let text = serialize_project(bus.project()).unwrap();
    let parsed: pixia_ir::Project = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 17);
    assert_eq!(parsed, *bus.project());
    let Some(Component::BossPattern(boss)) = parsed.scenes[0]
        .entities
        .last()
        .unwrap()
        .components
        .iter()
        .find(|component| matches!(component, Component::BossPattern(_)))
    else {
        panic!("bossPattern missing");
    };
    assert_eq!(boss.phases, phases);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_boss);
    bus.redo().unwrap();
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetBossPattern {
                entity,
                phases: Vec::new(),
            },
        )
        .is_err());
}

#[test]
fn set_difficulty_validates_range_and_undoes() {
    let (mut bus, _) = enemy_bus();
    assert_eq!(bus.project().difficulty, 1.0);
    let before = bus.project().clone();
    let tx = bus
        .execute_one(Actor::User, Command::SetDifficulty { difficulty: 1.75 })
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("difficulty")));
    assert_eq!(bus.project().difficulty, 1.75);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before);
    bus.redo().unwrap();
    assert_eq!(bus.project().difficulty, 1.75);
    // Out of range and no-change are rejected without touching the project.
    assert!(bus
        .execute_one(Actor::User, Command::SetDifficulty { difficulty: 9.0 })
        .is_err());
    assert!(bus
        .execute_one(Actor::User, Command::SetDifficulty { difficulty: 0.1 })
        .is_err());
    assert!(bus
        .execute_one(Actor::User, Command::SetDifficulty { difficulty: 1.75 })
        .is_err());
    assert_eq!(bus.project().difficulty, 1.75);
    // Commands on an entity without EnemyAi/BossPattern report ComponentNotFound.
    let entity = bus.project().scenes[0].entities[0].id;
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetAiWaypoints {
                entity,
                waypoints: Vec::new(),
            },
        )
        .is_err());
}
