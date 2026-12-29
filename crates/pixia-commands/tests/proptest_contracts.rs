use proptest::prelude::*;

use pixia_commands::{Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, AnimState, AnimTransition, Animation, AnimationBlend,
    AnimationCondition, Asset, AssetKind, Body, CameraSettings, CameraTarget, Collectible,
    Component, ComponentKind, Damage, Entity, FieldValue, FrameEvent, Health, Id, LoopMode,
    PlatformerMotor, Project, Scene, Sprite, StateMachine, Tag, Transform, Variable, VariableValue,
    ZoomZone,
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
        (0usize..8, 0usize..10).prop_map(|(entity_idx, kind_idx)| Op::AddComponent {
            entity_idx,
            kind_idx
        }),
        (0usize..8, 0usize..10).prop_map(|(entity_idx, kind_idx)| Op::RemoveComponent {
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
        ComponentKind::TopDownMotor => {
            Some(Component::TopDownMotor(pixia_ir::TopDownMotor::default()))
        }
        ComponentKind::RunnerMotor => {
            Some(Component::RunnerMotor(pixia_ir::RunnerMotor::default()))
        }
        ComponentKind::GridMotor => Some(Component::GridMotor(pixia_ir::GridMotor::default())),
        ComponentKind::MovingPlatform => Some(Component::MovingPlatform(
            pixia_ir::MovingPlatform::default(),
        )),
        ComponentKind::Crumble => Some(Component::Crumble(pixia_ir::Crumble::default())),
        ComponentKind::Health => Some(Component::Health(Health::default())),
        ComponentKind::Damage => Some(Component::Damage(Damage::default())),
        ComponentKind::Collectible => Some(Component::Collectible(Collectible::default())),
        ComponentKind::Tag => Some(Component::Tag(Tag {
            tags: vec!["enemy".into()],
        })),
        ComponentKind::CameraTarget => Some(Component::CameraTarget(CameraTarget::default())),
        ComponentKind::EnemyAi => Some(Component::EnemyAi(pixia_ir::EnemyAi::default())),
        ComponentKind::BossPattern => {
            Some(Component::BossPattern(pixia_ir::BossPattern::default()))
        }
        ComponentKind::ParticleEmitter => Some(Component::ParticleEmitter(
            pixia_ir::ParticleEmitter::default(),
        )),
        ComponentKind::Npc => None,
        ComponentKind::SoundEmitter => Some(Component::SoundEmitter(pixia_ir::SoundEmitter {
            clip: "coin".into(),
            ..pixia_ir::SoundEmitter::default()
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

    #[test]
    fn random_state_machines_validate_or_error_cleanly(
        frames in prop::collection::vec(0u16..6, 0..4),
        state_count in 1usize..5,
        targets in prop::collection::vec(0usize..5, 0..8),
        drop_state in any::<bool>(),
        raw_fps in prop::option::of(-100.0f32..200.0),
        crossfade in any::<bool>(),
    ) {
        let mut project = base_project();
        if let Some(asset) = project.assets.first_mut() {
            asset.frames = 4;
        }
        let asset_id = project.assets[0].id;
        let anim_id = project.allocate_id();
        let anim2_id = project.allocate_id();
        let fps = raw_fps.unwrap_or(8.0);
        let frame_list: Vec<u32> = frames.iter().map(|f| *f as u32).collect();
        let events = if frame_list.is_empty() {
            Vec::new()
        } else {
            vec![FrameEvent {
                frame: 0,
                kind: "footstep".into(),
            }]
        };
        project.animations.push(Animation {
            id: anim_id,
            name: "A".into(),
            asset: asset_id,
            frames: frame_list,
            fps,
            loop_mode: LoopMode::Loop,
            blend: if crossfade {
                AnimationBlend::Crossfade
            } else {
                AnimationBlend::Snap
            },
            events,
        });
        project.animations.push(Animation {
            id: anim2_id,
            name: "B".into(),
            asset: asset_id,
            frames: vec![0],
            fps: 8.0,
            loop_mode: LoopMode::Once,
            blend: AnimationBlend::Snap,
            events: Vec::new(),
        });
        let sm_id = project.allocate_id();
        let mut states: Vec<AnimState> = (0..state_count)
            .map(|index| AnimState {
                name: format!("s{index}"),
                animation: if index % 2 == 0 { anim_id } else { anim2_id },
                transitions: targets
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| k % state_count == index)
                    .map(|(_, target)| AnimTransition {
                        to: format!("s{}", target % state_count),
                        condition: AnimationCondition::Always,
                    })
                    .collect(),
            })
            .collect();
        if drop_state && states.len() > 1 {
            states.pop();
        }
        project.state_machines.push(StateMachine {
            id: sm_id,
            name: "M".into(),
            owner: None,
            initial: "s0".into(),
            states,
        });
        // Either valid (with optional warnings) or a typed error; never a panic.
        if project.validate().is_ok() {
            let text = serialize_project(&project).unwrap();
            let again = deserialize_project(&text).unwrap();
            assert_eq!(again, project);
            let _ = pixia_ir::animation_warnings(&project);
        }
    }

    #[test]
    fn animation_and_state_machine_commands_undo_and_redo_exactly(
        frames in prop::collection::vec(0u8..4, 1..4),
        fps in 1.0f32..60.0,
        crossfade in any::<bool>(),
    ) {
        let mut project = base_project();
        project.assets[0].frames = 4;
        let asset_id = project.assets[0].id;
        let initial = serialize_project(&project).unwrap();
        let mut bus = CommandBus::new(project).unwrap();

        let anim_id = Id(bus.project().next_id);
        let animation = Animation {
            id: anim_id,
            name: "Run".into(),
            asset: asset_id,
            frames: frames.iter().map(|frame| *frame as u32).collect(),
            fps,
            loop_mode: LoopMode::Loop,
            blend: if crossfade {
                AnimationBlend::Crossfade
            } else {
                AnimationBlend::Snap
            },
            events: vec![FrameEvent {
                frame: 0,
                kind: "footstep".into(),
            }],
        };
        bus.execute_one(Actor::User, Command::AddAnimation {
            animation: animation.clone(),
        })
        .unwrap();

        let machine_id = Id(bus.project().next_id);
        let machine = StateMachine {
            id: machine_id,
            name: "Hero".into(),
            owner: None,
            initial: "idle".into(),
            states: vec![AnimState {
                name: "idle".into(),
                animation: anim_id,
                transitions: vec![AnimTransition {
                    to: "idle".into(),
                    condition: AnimationCondition::Always,
                }],
            }],
        };
        bus.execute_one(Actor::User, Command::AddStateMachine {
            machine: machine.clone(),
        })
        .unwrap();

        let mut edited = animation.clone();
        edited.fps = (fps + 1.0).min(60.0);
        let mut applied = 2usize;
        if edited != animation {
            bus.execute_one(Actor::User, Command::SetAnimation {
                animation: edited.clone(),
            })
            .unwrap();
            applied += 1;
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
    fn autotile_matches_rule_table_for_random_neighbourhoods_and_borders(
        bits in 0u8..=255,
        border in prop_oneof![Just((0u32,0u32)), Just((29,9)), Just((0,9)), Just((29,0))]
    ) {
        use pixia_commands::starter_project;
        use pixia_ir::{autotile_variant, blob47_table, neighbour_mask, AutotileMode, TileCell};
        let project = starter_project("Autotile Property");
        let scene = project.scenes[0].id;
        let layer_id = project.scenes[0].layers[0].id;
        let (cx, cy) = border;
        let offsets: [(i32, i32, u8); 8] = [
            (0, -1, 1),
            (1, -1, 2),
            (1, 0, 4),
            (1, 1, 8),
            (0, 1, 16),
            (-1, 1, 32),
            (-1, 0, 64),
            (-1, -1, 128),
        ];
        let mut cells = Vec::new();
        for (dx, dy, bit) in offsets {
            if bits & bit == 0 {
                continue;
            }
            let x = cx as i32 + dx;
            let y = cy as i32 + dy;
            if x < 0 || y < 0 || x >= 30 || y >= 10 {
                continue;
            }
            cells.push(TileCell { x: x as u32, y: y as u32, tile: 1 });
        }
        let bus = CommandBus::new(project).unwrap();
        let mut bus = bus;
        if !cells.is_empty() {
            let _ = bus.execute_one(
                Actor::User,
                Command::PaintTiles { scene, layer: layer_id, cells },
            );
        }
        let layer = &bus.project().scenes[0].layers[0];
        let mask = neighbour_mask(layer, cx, cy);
        for (dx, dy, bit) in offsets {
            let x = cx as i32 + dx;
            let y = cy as i32 + dy;
            let inside = x >= 0 && y >= 0 && x < 30 && y < 10;
            let occupied = inside && layer.get_tile(x as u32, y as u32) != 0;
            prop_assert_eq!(mask & bit != 0, occupied);
        }
        let table = blob47_table();
        prop_assert_eq!(table.len(), 256);
        prop_assert_eq!(autotile_variant(AutotileMode::Full256, mask), mask as u16);
        prop_assert_eq!(autotile_variant(AutotileMode::Blob47, mask), table[mask as usize]);
        prop_assert!(autotile_variant(AutotileMode::Blob47, mask) < 47);
    }


    #[test]
    fn random_camera_settings_undo_redo_and_validation_are_total(
        stiffness in 0.05f32..35.0,
        lookahead in -10.0f32..600.0,
        deadzone_x in -0.1f32..0.6,
        zoom in 0.1f32..5.0,
        use_zone in any::<bool>(),
        zone_w in -5.0f32..400.0,
        zone_zoom in 0.1f32..5.0,
    ) {
        let mut bus = CommandBus::new(base_project()).unwrap();
        let scene = bus.project().scenes[0].id;
        let before = serialize_project(bus.project()).unwrap();
        let camera = CameraSettings {
            stiffness,
            lookahead,
            deadzone_x,
            deadzone_y: deadzone_x.clamp(0.0, 0.5),
            zoom,
            shake_decay: 1.8,
            zoom_zones: if use_zone {
                vec![ZoomZone {
                    x: 0.0,
                    y: 0.0,
                    width: zone_w,
                    height: 200.0,
                    zoom: zone_zoom,
                }]
            } else {
                Vec::new()
            },
            ..CameraSettings::default()
        };
        match bus.execute_one(Actor::User, Command::SetSceneCamera { scene, camera }) {
            Ok(_) => {
                let after = serialize_project(bus.project()).unwrap();
                bus.undo().unwrap();
                prop_assert_eq!(serialize_project(bus.project()).unwrap(), before.clone());
                bus.redo().unwrap();
                prop_assert_eq!(serialize_project(bus.project()).unwrap(), after);
            }
            Err(_) => {
                prop_assert_eq!(serialize_project(bus.project()).unwrap(), before);
            }
        }
    }

    #[test]
    fn arbitrary_camera_floats_validate_without_panicking(
        stiffness in proptest::prelude::any::<f32>(),
        lookahead in proptest::prelude::any::<f32>(),
        zoom in proptest::prelude::any::<f32>(),
        shake in proptest::prelude::any::<f32>(),
    ) {
        let mut project = base_project();
        project.scenes[0].camera = CameraSettings {
            stiffness,
            lookahead,
            zoom,
            shake_decay: shake,
            zoom_zones: vec![ZoomZone {
                x: stiffness,
                y: lookahead,
                width: zoom,
                height: shake,
                zoom,
            }],
            ..CameraSettings::default()
        };
        let _ = project.validate();
    }
}
