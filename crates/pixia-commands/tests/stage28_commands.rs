//! Stage 28 command contract tests: persistence options and level map
//! template through the Command Bus with inverse/undo/validation/schema 16.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, LevelMap, LevelMapNode, PersistenceSettings, Scene,
    Variable, VariableValue,
};

#[test]
fn persistence_and_level_map_commands_undo_and_validate() {
    let mut bus = CommandBus::new(starter_project("Save Commands")).unwrap();
    let scene_a = bus.project().scenes[0].id;
    let scene_b = pixia_ir::Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::CreateScene {
            scene: Scene::new(scene_b, "Level 2"),
        },
    )
    .unwrap();

    let before = bus.project().clone();
    let settings = PersistenceSettings {
        persist_scene_state: false,
        persist_quests_inventory: true,
        autosave_checkpoints: true,
        save_slots: 4,
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetPersistence {
                settings: settings.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("persistence")));
    assert_eq!(bus.project().persistence, settings);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before);
    bus.redo().unwrap();
    assert_eq!(bus.project().persistence.save_slots, 4);
    assert!(serialize_project(bus.project())
        .unwrap()
        .contains("\"persistence\""));
    // Invalid slot count rejected.
    for slots in [0, 6] {
        assert!(bus
            .execute_one(
                Actor::User,
                Command::SetPersistence {
                    settings: PersistenceSettings {
                        save_slots: slots,
                        ..settings.clone()
                    },
                },
            )
            .is_err());
    }

    let var_id = bus.project().variables[0].id;
    let before_map = bus.project().clone();
    let map = LevelMap {
        title_fa: "نقشهٔ مراحل".into(),
        title_en: "Level map".into(),
        nodes: vec![
            LevelMapNode {
                scene: scene_a,
                title_fa: "سطح یک".into(),
                title_en: "Level 1".into(),
                unlock_variable: None,
                stars_variable: Some(var_id),
            },
            LevelMapNode {
                scene: scene_b,
                title_fa: "سطح دو".into(),
                title_en: "Level 2".into(),
                unlock_variable: Some(var_id),
                stars_variable: Some(var_id),
            },
        ],
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetLevelMap {
                level_map: Some(map.clone()),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("levelMap")));
    assert_eq!(bus.project().level_map.as_ref(), Some(&map));
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_map);
    bus.redo().unwrap();
    let text = serialize_project(bus.project()).unwrap();
    let parsed = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 16);
    assert_eq!(parsed, *bus.project());
    assert_eq!(parsed.level_map, Some(map.clone()));

    // Referential integrity: missing scene, duplicate scene, text variable.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetLevelMap {
                level_map: Some(LevelMap {
                    nodes: vec![LevelMapNode {
                        scene: pixia_ir::Id(999),
                        ..map.nodes[0].clone()
                    }],
                    ..map.clone()
                }),
            },
        )
        .is_err());
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetLevelMap {
                level_map: Some(LevelMap {
                    nodes: vec![map.nodes[0].clone(), map.nodes[0].clone()],
                    ..map.clone()
                }),
            },
        )
        .is_err());
    let text_var = pixia_ir::Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::SetVariable {
            variable: Variable::global(
                text_var,
                "label",
                VariableValue::Text("not a number".into()),
            ),
        },
    )
    .unwrap();
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetLevelMap {
                level_map: Some(LevelMap {
                    nodes: vec![LevelMapNode {
                        stars_variable: Some(text_var),
                        ..map.nodes[0].clone()
                    }],
                    ..map.clone()
                }),
            },
        )
        .is_err());
    // Clearing the map works and is undoable.
    bus.execute_one(Actor::User, Command::SetLevelMap { level_map: None })
        .unwrap();
    assert!(bus.project().level_map.is_none());
    bus.undo().unwrap();
    assert_eq!(bus.project().level_map, Some(map));
}
