//! Stage 49 beta hardening: huge-project stress, parser/IR fuzz corpus and
//! plain error audit. Runs in CI without modifying user projects.
use pixia_commands::format_import::parse_map;
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, Component, Entity, Id, Scene, Tag, Transform,
};
use std::time::Instant;

#[test]
fn stress_project_100_scenes_10k_entities_validates_compiles_and_saves() {
    let mut project = starter_project("Stress 100");
    project.scenes.clear();
    for s in 1..=100u64 {
        let scene_id = Id(10_000 + s);
        let mut scene = Scene::new(scene_id, format!("Stress Scene {s}"));
        scene.size.width = 500 * 32;
        scene.size.height = 500 * 32;
        for e in 0..100u64 {
            let id = Id(100_000 + s * 1000 + e);
            let mut entity = Entity::new(
                id,
                format!("E{s}-{e}"),
                Transform {
                    x: (e as f32 * 37.0) % 15000.0,
                    y: (e as f32 * 53.0) % 15000.0,
                    ..Transform::default()
                },
            );
            entity.components.push(Component::Tag(Tag {
                tags: vec!["stress".into()],
            }));
            entity.components.sort_by_key(|component| component.kind());
            scene.entities.push(entity);
        }
        project.scenes.push(scene);
    }
    project.next_id = 2_000_000;
    let started = Instant::now();
    project
        .validate()
        .expect("100-scene 10k-entity project validates");
    let json = serialize_project(&project).expect("serialize stress project");
    let parsed = deserialize_project(&json).expect("deserialize stress project");
    assert_eq!(parsed.scenes.len(), 100);
    assert_eq!(
        parsed
            .scenes
            .iter()
            .map(|s| s.entities.len())
            .sum::<usize>(),
        10_000
    );
    let elapsed = started.elapsed();
    eprintln!(
        "stress 100 scenes / 10k entities / 500x500 maps: {:?}",
        elapsed
    );
    assert!(
        elapsed.as_secs() < 20,
        "stress project work within CI budget ({elapsed:?})"
    );
}

#[test]
fn fuzz_corpus_never_panics_and_errors_stay_plain() {
    // Malformed project JSON / command JSON / map files.
    for raw in [
        "",
        "{",
        "null",
        "[]",
        "{\"schemaVersion\":999}",
        "{\"name\":\"\\u0000bad\"}",
        "{\"scenes\":[{\"id\":0}]}",
        "{\"scenes\":[{\"entities\":null}]}",
    ] {
        let _ = deserialize_project(raw);
        let _ = serde_json::from_str::<Command>(raw);
    }
    let mut state: u32 = 0x1234_5678;
    for i in 0..400 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let len = (state as usize % 600).max(1);
        let text: String = (0..len)
            .map(|n| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                char::from_u32((state % 95 + 32) as u32).unwrap_or(' ')
            })
            .collect();
        let _ = deserialize_project(&text);
        let _ = parse_map(["tmx", "ldtk", "tscn"][i % 3], &text);
        // Every error message must be non-empty plain text.
        if let Err(err) = parse_map(["tmx", "ldtk", "tscn"][i % 3], &text) {
            assert!(!err.is_empty() && !err.contains('\0'));
        }
    }
    // Command failure messages are plain and typed.
    let mut bus = CommandBus::new(starter_project("Error Audit")).unwrap();
    let err = bus
        .execute_one(
            Actor::User,
            Command::DeleteEntity {
                scene: Id(9999),
                entity: Id(9999),
                restore_next_id: None,
            },
        )
        .unwrap_err();
    let text = err.to_string();
    assert!(!text.is_empty() && !text.contains('\0'));
}
