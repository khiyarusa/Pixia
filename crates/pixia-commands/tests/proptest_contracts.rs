use proptest::prelude::*;

use pixia_commands::{Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, Asset, AssetKind, Body, Collectible, Component,
    ComponentKind, Damage, Entity, FieldValue, Health, Id, PlatformerMotor, Project, Scene, Sprite,
    Tag, Transform, Variable, VariableValue,
};

fn base_project() -> Project {
    let mut project = Project::new("Prop Demo");
    let scene_a = project.allocate_id();
    let scene_b = project.allocate_id();
    let hero = project.allocate_id();
    let coin = project.allocate_id();
    let asset = project.allocate_id();
    let coins = project.allocate_id();
    project.assets.push(Asset {
        id: asset,
        name: "Hero".into(),
        kind: AssetKind::Sprite,
        path: "assets/hero.png".into(),
        source: "original".into(),
        licence: "CC0-1.0".into(),
        frames: 1,
    });
    project
        .variables
        .push(Variable::global(coins, "coins", VariableValue::Number(0.0)));
    let mut level_a = Scene::new(scene_a, "Level A");
    let mut hero_entity = Entity::new(hero, "Hero", Transform::default());
    hero_entity
        .components
        .push(Component::Sprite(Sprite::default()));
    hero_entity
        .components
        .push(Component::PlatformerMotor(PlatformerMotor::default()));
    level_a.entities.push(hero_entity);
    let mut level_b = Scene::new(scene_b, "Level B");
    let mut coin_entity = Entity::new(
        coin,
        "Coin",
        Transform {
            x: 10.0,
            y: 20.0,
            ..Transform::default()
        },
    );
    coin_entity
        .components
        .push(Component::Collectible(Collectible::default()));
    level_b.entities.push(coin_entity);
    project.scenes.push(level_a);
    project.scenes.push(level_b);
    project
}

fn pick_entity(project: &Project, idx: usize) -> Option<(Id, Id)> {
    let entities: Vec<(Id, Id)> = project
        .scenes
        .iter()
        .flat_map(|scene| {
            scene
                .entities
                .iter()
                .map(move |entity| (scene.id, entity.id))
        })
        .collect();
    if entities.is_empty() {
        None
    } else {
        Some(entities[idx % entities.len()])
    }
}

#[derive(Debug, Clone)]
enum Op {
    Create {
        scene_idx: usize,
        name: String,
        x: f32,
        y: f32,
    },
    Delete {
        entity_idx: usize,
    },
    Move {
        entity_idx: usize,
        x: f32,
        y: f32,
    },
    Rename {
        entity_idx: usize,
        name: String,
    },
    RenameScene {
        scene_idx: usize,
        name: String,
    },
    AddComponent {
        entity_idx: usize,
        kind_idx: usize,
    },
    RemoveComponent {
        entity_idx: usize,
        kind_idx: usize,
    },
    SetTransformField {
        entity_idx: usize,
        field_idx: usize,
        number: f32,
        flag: bool,
    },
}

fn op_strategy() -> impl Strategy<Value = Op> {
    let name = "[A-Za-z][A-Za-z0-9 ]{0,9}";
    prop_oneof![
        (0usize..8, name, -400.0f32..400.0, -400.0f32..400.0).prop_map(
            |(scene_idx, name, x, y)| Op::Create {
                scene_idx,
                name,
                x,
                y,
            }
        ),
        (0usize..8).prop_map(|entity_idx| Op::Delete { entity_idx }),
        (0usize..8, -400.0f32..400.0, -400.0f32..400.0).prop_map(|(entity_idx, x, y)| Op::Move {
            entity_idx,
            x,
            y
        }),
        (0usize..8, name).prop_map(|(entity_idx, name)| Op::Rename { entity_idx, name }),
        (0usize..8, name).prop_map(|(scene_idx, name)| Op::RenameScene { scene_idx, name }),
        (0usize..8, 0usize..8).prop_map(|(entity_idx, kind_idx)| Op::AddComponent {
            entity_idx,
            kind_idx
        }),
        (0usize..8, 0usize..8).prop_map(|(entity_idx, kind_idx)| Op::RemoveComponent {
            entity_idx,
            kind_idx
        }),
        (0usize..8, 0usize..7, -400.0f32..400.0, any::<bool>()).prop_map(
            |(entity_idx, field_idx, number, flag)| Op::SetTransformField {
                entity_idx,
                field_idx,
                number,
                flag,
            }
        ),
    ]
}

fn default_component(kind: ComponentKind) -> Option<Component> {
    match kind {
        ComponentKind::Transform => None,
        ComponentKind::Sprite => Some(Component::Sprite(Sprite::default())),
        ComponentKind::Body => Some(Component::Body(Body::default())),
        ComponentKind::PlatformerMotor => {
            Some(Component::PlatformerMotor(PlatformerMotor::default()))
        }
        ComponentKind::Health => Some(Component::Health(Health::default())),
        ComponentKind::Damage => Some(Component::Damage(Damage::default())),
        ComponentKind::Collectible => Some(Component::Collectible(Collectible::default())),
        ComponentKind::Tag => Some(Component::Tag(Tag {
            tags: vec!["enemy".into()],
        })),
    }
}

fn build_command(project: &Project, op: &Op) -> Option<Command> {
    match op {
        Op::Create {
            scene_idx,
            name,
            x,
            y,
        } => {
            let scene = project.scenes.get(scene_idx % project.scenes.len())?;
            Some(Command::create_entity(
                project,
                scene.id,
                name.clone(),
                *x,
                *y,
            ))
        }
        Op::Delete { entity_idx } => {
            let (scene, entity) = pick_entity(project, *entity_idx)?;
            Some(Command::DeleteEntity {
                scene,
                entity,
                restore_next_id: None,
            })
        }
        Op::Move { entity_idx, x, y } => {
            let (_, entity) = pick_entity(project, *entity_idx)?;
            Some(Command::move_entity(entity, *x, *y))
        }
        Op::Rename { entity_idx, name } => {
            let (_, entity) = pick_entity(project, *entity_idx)?;
            Some(Command::RenameEntity {
                entity,
                name: name.clone(),
            })
        }
        Op::RenameScene { scene_idx, name } => {
            let scene = project.scenes.get(scene_idx % project.scenes.len())?;
            Some(Command::RenameScene {
                scene: scene.id,
                name: name.clone(),
            })
        }
        Op::AddComponent {
            entity_idx,
            kind_idx,
        } => {
            let (_, entity) = pick_entity(project, *entity_idx)?;
            let kind = ComponentKind::ALL[kind_idx % ComponentKind::ALL.len()];
            let component = default_component(kind)?;
            let target = project
                .scenes
                .iter()
                .flat_map(|s| s.entities.iter())
                .find(|e| e.id == entity)?;
            if target.component(kind).is_some() {
                return None;
            }
            Some(Command::AddComponent { entity, component })
        }
        Op::RemoveComponent {
            entity_idx,
            kind_idx,
        } => {
            let (_, entity) = pick_entity(project, *entity_idx)?;
            let kind = ComponentKind::ALL[kind_idx % ComponentKind::ALL.len()];
            if kind == ComponentKind::Transform {
                return None;
            }
            let target = project
                .scenes
                .iter()
                .flat_map(|s| s.entities.iter())
                .find(|e| e.id == entity)?;
            target.component(kind)?;
            Some(Command::RemoveComponent { entity, kind })
        }
        Op::SetTransformField {
            entity_idx,
            field_idx,
            number,
            flag,
        } => {
            let (_, entity) = pick_entity(project, *entity_idx)?;
            let (field, value) = match field_idx % 7 {
                0 => ("x", FieldValue::Number(*number)),
                1 => ("y", FieldValue::Number(*number)),
                2 => ("rotation", FieldValue::Number(*number)),
                3 => ("scaleX", FieldValue::Number(number.abs() + 0.01)),
                4 => ("scaleY", FieldValue::Number(number.abs() + 0.01)),
                5 => ("flipX", FieldValue::Bool(*flag)),
                _ => ("flipY", FieldValue::Bool(*flag)),
            };
            Some(Command::set_field(
                entity,
                ComponentKind::Transform,
                field,
                value,
            ))
        }
    }
}

proptest! {
    #[test]
    fn random_command_sequence_undo_all_restores_byte_identical_ir(
        ops in prop::collection::vec(op_strategy(), 1..24)
    ) {
        let project = base_project();
        let initial = serialize_project(&project).unwrap();
        let mut bus = CommandBus::new(project).unwrap();
        let mut applied = 0usize;

        for op in &ops {
            let Some(command) = build_command(bus.project(), op) else {
                continue;
            };
            let before = serialize_project(bus.project()).unwrap();
            match bus.execute_one(Actor::User, command) {
                Ok(_) => {
                    applied += 1;
                    prop_assert!(bus.project().validate().is_ok());
                }
                Err(_) => {
                    prop_assert_eq!(serialize_project(bus.project()).unwrap(), before);
                }
            }
        }
        let final_state = serialize_project(bus.project()).unwrap();

        for _ in 0..applied {
            prop_assert!(bus.undo().unwrap().is_some());
        }
        prop_assert_eq!(serialize_project(bus.project()).unwrap(), initial);

        for _ in 0..applied {
            prop_assert!(bus.redo().unwrap().is_some());
        }
        prop_assert_eq!(serialize_project(bus.project()).unwrap(), final_state);
    }

    #[test]
    fn random_projects_serialize_deterministically_and_round_trip(
        name in "[A-Za-z][A-Za-z0-9 ]{0,12}",
        x in -1000.0f32..1000.0,
        y in -1000.0f32..1000.0,
        opacity in 0.0f32..1.0,
        scene_count in 0usize..4,
    ) {
        let mut project = Project::new(name);
        for i in 0..scene_count {
            let scene_id = project.allocate_id();
            let entity_id = project.allocate_id();
            let mut entity = Entity::new(
                entity_id,
                format!("Entity {i}"),
                Transform { x, y, ..Transform::default() },
            );
            entity.components.push(Component::Sprite(Sprite {
                opacity,
                ..Sprite::default()
            }));
            let mut scene = Scene::new(scene_id, format!("Scene {i}"));
            scene.entities.push(entity);
            project.scenes.push(scene);
        }
        let json = serialize_project(&project).unwrap();
        prop_assert_eq!(serialize_project(&project).unwrap(), json.clone());
        prop_assert_eq!(deserialize_project(&json).unwrap(), project);
    }

    #[test]
    fn random_tile_paint_erase_sequences_keep_chunk_invariants(
        steps in proptest::collection::vec(
            (0u32..60, 0u32..34, 0u16..4, 0u32..40),
            1..30
        )
    ) {
        use pixia_commands::starter_project;
        use pixia_ir::TileCell;
        let project = starter_project("Tiles Property");
        let initial = serialize_project(&project).unwrap();
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let mut bus = CommandBus::new(project).unwrap();
        let mut applied = 0usize;

        for (x, y, tile, run) in steps {
            // Keep coordinates in bounds (30x17 tiles) with varied runs.
            let base_x = x % 28;
            let base_y = y % 15;
            let cells: Vec<TileCell> = (0..(run % 8) + 1)
                .map(|offset| TileCell {
                    x: (base_x + offset) % 30,
                    y: base_y,
                    tile,
                })
                .collect();
            let command = Command::PaintTiles { scene, layer, cells };
            let result = bus.execute_one(Actor::User, command);
            if result.is_ok() {
                applied += 1;
                prop_assert!(bus.project().validate().is_ok());
                let tile_layer = &bus.project().scenes[0].layers[0];
                let chunks_sorted = tile_layer
                    .chunks
                    .windows(2)
                    .all(|w| (w[0].y, w[0].x) < (w[1].y, w[1].x));
                prop_assert!(chunks_sorted);
                for chunk in &tile_layer.chunks {
                    prop_assert!(!chunk.cells.is_empty());
                    let cells_sorted = chunk
                        .cells
                        .windows(2)
                        .all(|w| (w[0].y, w[0].x) < (w[1].y, w[1].x));
                    prop_assert!(cells_sorted);
                    let cells_valid = chunk
                        .cells
                        .iter()
                        .all(|c| c.tile != 0 && c.x < 32 && c.y < 32);
                    prop_assert!(cells_valid);
                }
            }
        }
        for _ in 0..applied {
            prop_assert!(bus.undo().unwrap().is_some());
        }
        prop_assert_eq!(serialize_project(bus.project()).unwrap(), initial);
    }

    #[test]
    fn validation_and_parsing_never_panic_on_random_input(
        bad_ref in 0u64..5000,
        raw_json in "\\PC{0,120}"
    ) {
        let mut project = base_project();
        project.scenes[0].entities[0].components.push(Component::Tag(Tag {
            tags: vec!["hero".into()],
        }));
        let entity = &mut project.scenes[0].entities[0];
        entity.components.push(Component::Sprite(Sprite {
            asset: Some(Id(bad_ref)),
            ..Sprite::default()
        }));
        // Either valid (if id happened to exist) or a typed error; never a panic.
        let _ = project.validate();
        let _ = deserialize_project(&raw_json);
    }
}
