//! Stage 28 save-system playtests: slot export/import with identical tick
//! hash, scene-state restore, persistent variable profile, legacy v1 migration,
//! corrupt/unsupported rejection, checkpoint serial and level-map switching.
use pixia_commands::{starter_project, topdown_template};
use pixia_ir::{
    Body, Component, Entity, PersistenceSettings, Tag, Transform, Variable, VariableValue,
};
use pixia_physics::ACTION_RIGHT;
use pixia_runtime_wasm::RuntimeEngine;

fn json_engine(engine: &RuntimeEngine) -> serde_json::Value {
    serde_json::from_str(&engine.story_state_json()).expect("story json")
}

fn var_index(engine: &RuntimeEngine, name: &str) -> usize {
    engine
        .data()
        .variables
        .iter()
        .position(|variable| variable.name == name)
        .unwrap_or_else(|| panic!("variable {name} missing"))
}

#[test]
fn save_reload_restores_identical_hash_scene_and_story() {
    let project = topdown_template("Save Playtest").unwrap();
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(42)).unwrap();

    // Take the quest + items, use a potion, move the hero for a while.
    assert_eq!(engine.interact(), 1);
    assert_eq!(engine.dialogue_choose(0), 1);
    assert_eq!(engine.dialogue_choose(0), 1);
    assert_eq!(engine.item_use(0), 1);
    engine.set_input(ACTION_RIGHT);
    for _ in 0..40 {
        engine.step();
    }
    engine.set_input(0);
    engine.step();

    let meta = r#"{"slot":1,"timestampMs":123456789,"thumbnail":"data:image/png;base64,AAAA"}"#;
    let save_json = engine.export_save_json(meta);
    let parsed: serde_json::Value = serde_json::from_str(&save_json).unwrap();
    assert_eq!(parsed["saveVersion"], 2);
    assert_eq!(parsed["slot"], 1);
    assert_eq!(parsed["timestampMs"], 123456789);
    assert_eq!(parsed["sceneName"], "Village");
    assert_eq!(parsed["thumbnail"], "data:image/png;base64,AAAA");
    assert!(parsed["sim"].is_object());
    assert!(parsed["story"].is_object());
    assert!(parsed["variables"].as_array().unwrap().len() >= 3);

    let saved_hash = engine.tick_hash();
    let saved_story = engine.story_state_json();
    let saved_vars: Vec<f64> = (0..engine.variable_count())
        .map(|index| engine.variable_value(index))
        .collect();
    let saved_scene = engine.active_scene_index();

    let (_compiled2, mut restored) =
        RuntimeEngine::compile_and_start(&project, &[], Some(999)).unwrap();
    assert_eq!(restored.import_save_json(&save_json), 1);
    assert_eq!(restored.tick_hash(), saved_hash);
    assert_eq!(restored.active_scene_index(), saved_scene);
    assert_eq!(restored.story_state_json(), saved_story);
    assert_eq!(restored.tick_count(), engine.tick_count());
    let restored_vars: Vec<f64> = (0..restored.variable_count())
        .map(|index| restored.variable_value(index))
        .collect();
    assert_eq!(restored_vars, saved_vars);

    // Future ticks stay deterministic and identical after reload.
    engine.set_input(ACTION_RIGHT);
    restored.set_input(ACTION_RIGHT);
    for _ in 0..25 {
        engine.step();
        restored.step();
        assert_eq!(engine.tick_hash(), restored.tick_hash());
    }

    // Save from the second scene; a fresh engine restores that scene too.
    let scene_b = project.scenes[1].id;
    assert_eq!(engine.start_scene(scene_b), 1);
    engine.step();
    let scene_json = engine.export_save_json(r#"{"slot":2,"timestampMs":5}"#);
    let (_compiled3, mut scene_loaded) =
        RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
    assert_eq!(scene_loaded.active_scene_index(), 0);
    assert_eq!(scene_loaded.import_save_json(&scene_json), 1);
    assert_eq!(scene_loaded.active_scene_index(), 1);
    assert_eq!(scene_loaded.tick_hash(), engine.tick_hash());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&scene_json).unwrap()["sceneName"],
        "Sunken Vault"
    );
}

#[test]
fn legacy_v1_save_migrates_and_corrupt_or_future_saves_are_rejected() {
    let project = topdown_template("Migration Playtest").unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(3)).unwrap();
    let before_hash = engine.tick_hash();
    let before_story = engine.story_state_json();
    // Legacy stage 27 StorySaveState JSON without saveVersion.
    let legacy = r#"{
      "variables": [{"type":"number","value":1.0},{"type":"number","value":50.0},{"type":"number","value":5.0}],
      "questActive": [false],
      "questDone": [true],
      "inventory": [2, 1, 1],
      "equipped": [false, true, false]
    }"#;
    assert_eq!(engine.import_save_json(legacy), 2);
    let parsed = json_engine(&engine);
    assert_eq!(parsed["quests"][0]["state"], "done");
    assert_eq!(parsed["inventory"][0]["count"], 2);
    assert_eq!(parsed["inventory"][1]["equipped"], true);
    assert_eq!(parsed["inventory"][2]["count"], 1);
    assert!((engine.variable_value(var_index(&engine, "keys")) - 1.0).abs() < 0.001);
    assert!((engine.variable_value(var_index(&engine, "rewards")) - 50.0).abs() < 0.001);

    // Save version 1 marker also migrates.
    let legacy_v1 = r#"{"saveVersion":1,"variables":[],"questActive":[false],"questDone":[false],"inventory":[0,0,0],"equipped":[false,false,false]}"#;
    assert_eq!(engine.import_save_json(legacy_v1), 2);

    // Corrupt JSON, wrong shape, future version are rejected without mutation.
    let snapshot_hash = engine.tick_hash();
    let snapshot_story = engine.story_state_json();
    for bad in [
        "{broken",
        "[]",
        "{}",
        r#"{"saveVersion":99,"variables":[]}"#,
        r#"{"saveVersion":2,"variables":"nope","sim":{}}"#,
    ] {
        assert_eq!(engine.import_save_json(bad), 0, "bad save: {bad}");
        assert_eq!(engine.tick_hash(), snapshot_hash);
        assert_eq!(engine.story_state_json(), snapshot_story);
    }
    assert_ne!(before_hash, 0);
    assert!(!before_story.is_empty());
}

#[test]
fn persistent_variable_flags_only_save_flagged_vars_and_restore_into_profile() {
    let mut project = starter_project("Persistent Playtest");
    project.variables[0].name = "stars".into();
    project.variables[0].persistent = true;
    let temp_id = project.allocate_id();
    project.variables.push(Variable::global(
        temp_id,
        "temp",
        VariableValue::Number(0.0),
    ));
    let hero_id = project.allocate_id();
    let mut hero = Entity::new(
        hero_id,
        "Hero",
        Transform {
            x: 80.0,
            y: 240.0,
            ..Transform::default()
        },
    );
    hero.components.push(Component::Body(Body::default()));
    hero.components.push(Component::Tag(Tag {
        tags: vec!["player".into()],
    }));
    hero.components.sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(hero);
    project.validate().unwrap();

    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
    engine.set_variable_number(var_index(&engine, "stars") as u32, 2.0);
    engine.set_variable_number(var_index(&engine, "temp") as u32, 7.0);
    let profile = engine.persistent_variables_json();
    let parsed: serde_json::Value = serde_json::from_str(&profile).unwrap();
    let vars = parsed["variables"].as_array().unwrap();
    assert_eq!(vars.len(), 1);
    assert_eq!(vars[0]["name"], "stars");
    assert!(!profile.contains("temp"));

    let (_compiled2, mut fresh) = RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
    assert_eq!(fresh.load_persistent_variables(&profile), 1);
    assert!((fresh.variable_value(var_index(&fresh, "stars")) - 2.0).abs() < 0.001);
    assert_eq!(fresh.variable_value(var_index(&fresh, "temp")), 0.0);
    assert_eq!(fresh.load_persistent_variables("{bad"), 0);
}

#[test]
fn persistence_options_toggle_scene_and_story_restore() {
    let mut project = topdown_template("Options Playtest").unwrap();
    project.persistence = PersistenceSettings {
        persist_scene_state: false,
        persist_quests_inventory: false,
        autosave_checkpoints: true,
        save_slots: 2,
    };
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(13)).unwrap();
    assert_eq!(engine.interact(), 1);
    assert_eq!(engine.dialogue_choose(0), 1);
    assert_eq!(engine.dialogue_choose(0), 1);
    let scene_b = project.scenes[1].id;
    assert_eq!(engine.start_scene(scene_b), 1);
    let save_json = engine.export_save_json(r#"{"slot":1,"timestampMs":10}"#);
    let parsed: serde_json::Value = serde_json::from_str(&save_json).unwrap();
    assert!(parsed["sim"].is_null());
    assert!(parsed["story"].is_null());

    let (_compiled2, mut restored) =
        RuntimeEngine::compile_and_start(&project, &[], Some(13)).unwrap();
    assert_eq!(restored.import_save_json(&save_json), 1);
    // Scene state + quest/inventory options off: keep the fresh scene/story.
    assert_eq!(restored.active_scene_index(), 0);
    assert_eq!(json_engine(&restored)["quests"][0]["state"], "inactive");
    assert_eq!(json_engine(&restored)["inventory"][0]["count"], 0);
}

#[test]
fn checkpoint_serial_increments_when_touching_checkpoint_tag() {
    let mut project = starter_project("Checkpoint Playtest");
    let hero_id = project.allocate_id();
    let mut hero = Entity::new(
        hero_id,
        "Hero",
        Transform {
            x: 120.0,
            y: 240.0,
            ..Transform::default()
        },
    );
    hero.components.push(Component::Body(Body {
        width: 32.0,
        height: 32.0,
        ..Body::default()
    }));
    hero.components.push(Component::Tag(Tag {
        tags: vec!["player".into()],
    }));
    hero.components.sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(hero);
    let checkpoint_id = project.allocate_id();
    let mut checkpoint = Entity::new(
        checkpoint_id,
        "Checkpoint",
        Transform {
            x: 144.0,
            y: 240.0,
            ..Transform::default()
        },
    );
    checkpoint.components.push(Component::Body(Body {
        kind: pixia_ir::BodyKind::Static,
        width: 32.0,
        height: 32.0,
        layer: 8,
        mask: u32::MAX,
        trigger: true,
        ..Body::default()
    }));
    checkpoint.components.push(Component::Tag(Tag {
        tags: vec!["checkpoint".into()],
    }));
    checkpoint
        .components
        .sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(checkpoint);
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(1)).unwrap();
    let before = engine.checkpoint_serial();
    for _ in 0..6 {
        engine.set_input(ACTION_RIGHT);
        engine.step();
    }
    assert!(engine.checkpoint_serial() > before);
}
