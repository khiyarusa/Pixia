//! Stage 26 command contract tests: typed particle emitter + scene weather
//! commands with inverse, undo/redo, validation and schema 14 round-trip.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, Component, ParticleEmitter, ParticlePreset,
    WeatherKind, WeatherSettings,
};

#[test]
fn set_particle_emitter_undoes_and_validates() {
    let mut bus = CommandBus::new(starter_project("Effects Commands")).unwrap();
    let scene = bus.project().scenes[0].id;
    bus.execute_one(
        Actor::User,
        Command::create_entity(bus.project(), scene, "Torch", 180.0, 260.0),
    )
    .unwrap();
    let entity = bus.project().scenes[0].entities.last().unwrap().id;
    bus.execute_one(
        Actor::User,
        Command::AddComponent {
            entity,
            component: Component::ParticleEmitter(ParticleEmitter::default()),
        },
    )
    .unwrap();
    let before = bus.project().clone();
    let tuned = ParticleEmitter {
        preset: ParticlePreset::Sparkle,
        rate: 48.0,
        lifetime: 1.2,
        speed: 140.0,
        spread: 180.0,
        size: 3.5,
        color: "#ff8800".into(),
        active: true,
        visual_only: true,
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetParticleEmitter {
                entity,
                emitter: tuned.clone(),
            },
        )
        .unwrap();
    assert!(tx.label_en.contains("emitter"));
    assert!(tx.events.iter().any(|event| event.entity_id == Some(entity)
        && event.field.as_deref() == Some("particleEmitter")));
    let Some(Component::ParticleEmitter(emitter)) = bus.project().scenes[0]
        .entities
        .last()
        .unwrap()
        .components
        .iter()
        .find(|component| matches!(component, Component::ParticleEmitter(_)))
    else {
        panic!("particle emitter missing");
    };
    assert_eq!(*emitter, tuned);
    assert!(bus.undo().unwrap().is_some());
    assert_eq!(bus.project(), &before);
    assert!(bus.redo().unwrap().is_some());
    // Reject bad values without changing the project.
    let after = bus.project().clone();
    for bad in [
        ParticleEmitter {
            rate: 9999.0,
            ..tuned.clone()
        },
        ParticleEmitter {
            size: 0.1,
            ..tuned.clone()
        },
        ParticleEmitter {
            color: "orange".into(),
            ..tuned.clone()
        },
        ParticleEmitter {
            spread: 400.0,
            ..tuned.clone()
        },
    ] {
        assert!(bus
            .execute_one(
                Actor::User,
                Command::SetParticleEmitter {
                    entity,
                    emitter: bad
                }
            )
            .is_err());
    }
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetParticleEmitter {
                entity,
                emitter: tuned,
            },
        )
        .is_err());
    assert_eq!(bus.project(), &after);
}

#[test]
fn set_scene_weather_round_trips_schema_14() {
    let mut bus = CommandBus::new(starter_project("Weather Commands")).unwrap();
    let scene = bus.project().scenes[0].id;
    assert!(bus.project().scenes[0].weather.is_none());
    let rain = WeatherSettings {
        kind: WeatherKind::Rain,
        intensity: 0.75,
        wind: -40.0,
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetSceneWeather {
                scene,
                weather: Some(rain.clone()),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.scene_id == Some(scene) && event.field.as_deref() == Some("weather")));
    assert_eq!(bus.project().scenes[0].weather.as_ref(), Some(&rain));
    let text = serialize_project(bus.project()).unwrap();
    let parsed = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 17);
    assert_eq!(parsed, *bus.project());
    assert_eq!(parsed.scenes[0].weather.as_ref(), Some(&rain));
    bus.undo().unwrap();
    assert!(bus.project().scenes[0].weather.is_none());
    bus.redo().unwrap();
    assert_eq!(bus.project().scenes[0].weather.as_ref(), Some(&rain));
    // Out-of-range weather is rejected.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetSceneWeather {
                scene,
                weather: Some(WeatherSettings {
                    kind: WeatherKind::Snow,
                    intensity: 2.0,
                    wind: 0.0,
                }),
            },
        )
        .is_err());
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetSceneWeather {
                scene,
                weather: Some(WeatherSettings {
                    kind: WeatherKind::Fireflies,
                    intensity: 0.5,
                    wind: 900.0,
                }),
            },
        )
        .is_err());
    // Clearing weather back to None works.
    bus.execute_one(
        Actor::User,
        Command::SetSceneWeather {
            scene,
            weather: None,
        },
    )
    .unwrap();
    assert!(bus.project().scenes[0].weather.is_none());
}
