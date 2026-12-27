//! Stage 16 audio playtests: baked settings/scene music, behaviour card sound
//! events and deterministic spatial SoundEmitter pan/volume.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, Asset, AssetKind, AudioSettings, Behaviour, BehaviourAction,
    BehaviourCard, BehaviourTrigger, Body, Component, Entity, Id, PlatformerMotor, SoundEmitter,
    Tag, Transform,
};
use pixia_physics::ACTION_RIGHT;
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    deserialize_project(include_str!("../../../templates/platformer/project.json"))
        .expect("template project deserializes")
}

fn sound_project() -> pixia_ir::Project {
    let mut project = starter_project("Audio Playtest");
    project.scenes[0].size.width = 1920;
    project.scenes[0].size.height = 540;
    let hero_id = project.allocate_id();
    let mut hero = Entity::new(
        hero_id,
        "Hero",
        Transform {
            x: 64.0,
            y: 300.0,
            ..Transform::default()
        },
    );
    hero.components.push(Component::Body(Body::default()));
    hero.components
        .push(Component::PlatformerMotor(PlatformerMotor::default()));
    hero.components.push(Component::Tag(Tag {
        tags: vec!["player".into()],
    }));
    project.scenes[0].entities.push(hero);
    project.audio = AudioSettings {
        master_volume: 0.9,
        music_volume: 0.7,
        sfx_volume: 0.8,
        ui_volume: 0.6,
        muted_on_blur: true,
        crossfade: 1.2,
        loop_start: 0.1,
        loop_end: 1.4,
    };
    project
}

#[test]
fn template_bakes_audio_settings_and_scene_music() {
    let project = template_project();
    project.validate().unwrap();
    let (compiled, _engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(compiled.data.audio.music_volume, 0.8);
    let music_id = compiled.data.scenes[0].music.unwrap();
    let asset = compiled
        .data
        .assets
        .iter()
        .find(|asset| asset.id == music_id)
        .unwrap();
    assert!(asset.path.ends_with("music.wav"));
}

#[test]
fn behaviour_cards_emit_typed_sound_music_and_stop_events() {
    let mut bus = CommandBus::new(template_project()).unwrap();
    let hero = bus.project().scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Hero")
        .unwrap()
        .id;
    let behaviour = Behaviour {
        id: Id(bus.project().next_id),
        name: "Audio Cards".into(),
        owner: Some(hero),
        cards: vec![
            BehaviourCard {
                trigger: BehaviourTrigger::OnStart,
                action: BehaviourAction::PlaySound {
                    clip: "coin".into(),
                    volume: 0.4,
                },
            },
            BehaviourCard {
                trigger: BehaviourTrigger::OnStart,
                action: BehaviourAction::PlayMusic {
                    clip: "music".into(),
                    crossfade: 1.5,
                },
            },
            BehaviourCard {
                trigger: BehaviourTrigger::OnStart,
                action: BehaviourAction::StopSound {
                    clip: "coin".into(),
                },
            },
        ],
        script: None,
    };
    bus.execute_one(Actor::User, Command::AttachBehaviour { behaviour })
        .unwrap();
    let project = bus.project().clone();
    project.validate().unwrap();
    let (_compiled, engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(engine.sound_serial(), 2);
    assert_eq!(engine.last_sound(), "music");
    assert_eq!(engine.last_sound_kind(), 1);
    assert!((engine.last_sound_crossfade() - 1.5).abs() < 1e-6);
    assert_eq!(engine.sound_stop_serial(), 1);
    assert_eq!(engine.last_stop(), "coin");

    let mut project = template_project();
    let hero_id = project.scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Hero")
        .unwrap()
        .id;
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "One Shot".into(),
        owner: Some(hero_id),
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::PlaySound {
                clip: "jump".into(),
                volume: 0.35,
            },
        }],
        script: None,
    });
    project.next_id += 1;
    project.validate().unwrap();
    let (_compiled, engine) = RuntimeEngine::compile_and_start(&project, &[], Some(3)).unwrap();
    assert_eq!(engine.last_sound_kind(), 0);
    assert_eq!(engine.last_sound(), "jump");
    assert!((engine.last_sound_volume() - 0.35).abs() < 1e-6);
    assert_eq!(engine.last_sound_pan(), 0.0);
}

fn emitter_scene(spatial: bool) -> (pixia_ir::Project, Id) {
    let mut project = sound_project();
    let emitter_id = project.allocate_id();
    let mut emitter = Entity::new(
        emitter_id,
        "Waterfall",
        Transform {
            x: 1500.0,
            y: 100.0,
            ..Transform::default()
        },
    );
    emitter
        .components
        .push(Component::SoundEmitter(SoundEmitter {
            clip: "coin".into(),
            volume: 0.6,
            looping: true,
            spatial,
        }));
    project.scenes[0].entities.push(emitter);
    project.validate().unwrap();
    (project, emitter_id)
}

#[test]
fn sound_emitter_spatial_pan_and_volume_follow_camera_deterministically() {
    let run = || {
        let (project, emitter_id) = emitter_scene(true);
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
        assert_eq!(engine.sound_emitter_count(), 1);
        assert_eq!(engine.sound_emitter_id(0), Some(emitter_id));
        let mut trace = Vec::new();
        for _ in 0..600 {
            engine.set_input(ACTION_RIGHT);
            engine.step();
            trace.push((
                engine.sound_emitter_pan(0),
                engine.sound_emitter_volume(0),
                engine.camera_x(),
            ));
        }
        trace
    };
    let trace_a = run();
    let trace_b = run();
    assert_eq!(trace_a, trace_b, "emitter replay is deterministic");
    let first = trace_a[0];
    let last = trace_a[599];
    assert!(first.0 > 0.5, "starts to the right: {:?}", first);
    assert!(
        last.0 < first.0 - 0.2,
        "pans left as camera travels: {:?}",
        last
    );
    assert!(last.1 > first.1, "gets louder as camera approaches");
    assert!(last.2 > first.2, "camera actually travelled");
    for (pan, volume, _) in &trace_a {
        assert!((-1.0..=1.0).contains(pan));
        assert!((*volume - 0.6 * (1.0 - 0.45 * pan.abs()).max(0.15)).abs() < 1e-4);
        assert!(*volume <= 0.6 + 1e-5);
    }

    let (project, _) = emitter_scene(false);
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
    for _ in 0..30 {
        engine.set_input(0);
        engine.step();
    }
    assert_eq!(engine.sound_emitter_pan(0), 0.0);
    assert!((engine.sound_emitter_volume(0) - 0.6).abs() < 1e-6);
    assert!(engine.sound_emitter_looping(0));
}

#[test]
fn invalid_audio_settings_music_and_emitters_are_typed_errors() {
    let mut project = starter_project("Bad Audio");
    project.audio.music_volume = 1.5;
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidAudio { .. })
    ));

    let mut project = starter_project("Bad Loop");
    project.audio.loop_start = 2.0;
    project.audio.loop_end = 1.0;
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidAudio { .. })
    ));

    let mut project = starter_project("Bad Scene Music");
    project.scenes[0].music = Some(Id(999));
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidAudio { .. })
    ));

    let mut project = starter_project("Bad Emitter");
    let mut entity = Entity::new(Id(50), "Speaker", Transform::default());
    entity
        .components
        .push(Component::SoundEmitter(SoundEmitter {
            clip: String::new(),
            volume: 2.0,
            looping: false,
            spatial: true,
        }));
    project.scenes[0].entities.push(entity);
    project.next_id = 51;
    assert!(project.validate().is_err());

    let mut bus = CommandBus::new(starter_project("Audio Reject")).unwrap();
    let before = pixia_ir::serialize_project(bus.project()).unwrap();
    let err = bus
        .execute_one(
            Actor::User,
            Command::SetAudioSettings {
                settings: AudioSettings {
                    crossfade: 9.0,
                    ..AudioSettings::default()
                },
            },
        )
        .unwrap_err();
    assert!(matches!(err, pixia_commands::CommandError::Validation(_)));
    assert_eq!(pixia_ir::serialize_project(bus.project()).unwrap(), before);

    let mut project = starter_project("Good Music");
    let scene_id = project.scenes[0].id;
    let music_id = project.allocate_id();
    project.assets.push(Asset {
        id: music_id,
        name: "Loop".into(),
        kind: AssetKind::Music,
        path: "assets-cc0/pixia-original/audio/music.wav".into(),
        source: "test".into(),
        licence: "CC0-1.0".into(),
        frames: 1,
    });
    project.scenes[0].music = Some(music_id);
    project.validate().unwrap();
    let mut bus = CommandBus::new(project).unwrap();
    bus.execute_one(
        Actor::User,
        Command::SetSceneMusic {
            scene: scene_id,
            music: None,
        },
    )
    .unwrap();
    assert_eq!(bus.project().scenes[0].music, None);
    bus.undo().unwrap();
    assert_eq!(bus.project().scenes[0].music, Some(music_id));

    // Sound assets cannot be used as scene music.
    let mut project = starter_project("Wrong Music Kind");
    let scene_id = project.scenes[0].id;
    let sound_id = project.allocate_id();
    project.assets.push(Asset {
        id: sound_id,
        name: "SFX".into(),
        kind: AssetKind::Sound,
        path: "assets-cc0/pixia-original/audio/coin.wav".into(),
        source: "test".into(),
        licence: "CC0-1.0".into(),
        frames: 1,
    });
    project.scenes[0].music = Some(sound_id);
    assert!(project.validate().is_err());
    let _ = scene_id;
}
