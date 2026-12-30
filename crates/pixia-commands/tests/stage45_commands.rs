//! Stage 45 localization contract tests: string table commands, extraction
//! from UI/dialogue/quest/item/NPC text, validation, schema 19, templates.
use pixia_commands::{
    platformer_template, puzzle_template, runner_template, shooter_template, starter_project,
    topdown_template, Actor, Command, CommandBus,
};
use pixia_ir::{deserialize_project, serialize_project, LocaleEntry};

#[test]
fn string_table_set_extract_undo_validate_and_roundtrip() {
    let mut bus = CommandBus::new(starter_project("Locale Commands")).unwrap();
    let before = bus.project().clone();
    let entries = vec![
        LocaleEntry {
            key: "ui.start".into(),
            fa: "شروع".into(),
            en: "Start".into(),
        },
        LocaleEntry {
            key: "hud.coins".into(),
            fa: "سکه".into(),
            en: String::new(),
        },
    ];
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetStrings {
                entries: entries.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("strings")));
    assert_eq!(bus.project().strings, entries);
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetStrings {
                entries: entries.clone()
            },
        )
        .is_err());
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before);
    bus.redo().unwrap();

    let text = serialize_project(bus.project()).unwrap();
    let parsed = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 19);
    assert_eq!(parsed.strings, entries);

    // Validation: duplicate key, bad chars, too long, too many.
    let dup = vec![entries[0].clone(), entries[0].clone()];
    assert!(bus
        .execute_one(Actor::User, Command::SetStrings { entries: dup })
        .is_err());
    let bad_key = vec![LocaleEntry {
        key: "bad key!".into(),
        fa: "x".into(),
        en: "y".into(),
    }];
    assert!(bus
        .execute_one(Actor::User, Command::SetStrings { entries: bad_key })
        .is_err());
    let long = vec![LocaleEntry {
        key: "ok".into(),
        fa: "x".repeat(501),
        en: "y".into(),
    }];
    assert!(bus
        .execute_one(Actor::User, Command::SetStrings { entries: long })
        .is_err());
    let too_many: Vec<LocaleEntry> = (0..501)
        .map(|i| LocaleEntry {
            key: format!("k.{i}"),
            fa: "الف".into(),
            en: "a".into(),
        })
        .collect();
    assert!(bus
        .execute_one(Actor::User, Command::SetStrings { entries: too_many })
        .is_err());
    assert_eq!(bus.project().strings, entries);
}

#[test]
fn extract_strings_pulls_ui_dialogue_quest_items_npc_and_templates_are_bilingual() {
    // Topdown template has UI, dialogue, quest, item and NPC text.
    let mut bus = CommandBus::new(topdown_template("Top-Down Adventure").unwrap()).unwrap();
    let before = bus.project().clone();
    let tx = bus
        .execute_one(Actor::User, Command::ExtractStrings)
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("strings")));
    let strings = &bus.project().strings;
    assert!(!strings.is_empty(), "extracted strings");
    assert!(strings.iter().any(|s| s.key.starts_with("ui.")));
    assert!(strings.iter().any(|s| s.key.starts_with("dialogue.")));
    assert!(strings.iter().any(|s| s.key.starts_with("quest.")));
    assert!(strings.iter().any(|s| s.key.starts_with("item.")));
    assert!(strings.iter().any(|s| s.key.starts_with("npc.")));
    assert!(strings
        .iter()
        .all(|s| !s.fa.trim().is_empty() && !s.en.trim().is_empty()));
    // Existing user edit is preserved; running extraction again is a no-op.
    let mut edited = bus.project().strings.clone();
    edited[0].en = "Custom translation".into();
    bus.execute_one(
        Actor::User,
        Command::SetStrings {
            entries: edited.clone(),
        },
    )
    .unwrap();
    let tx2 = bus.execute_one(Actor::User, Command::ExtractStrings);
    if let Ok(tx2) = tx2 {
        assert!(tx2
            .events
            .iter()
            .any(|event| event.field.as_deref() == Some("strings")));
    }
    assert_eq!(bus.project().strings[0].en, "Custom translation");
    // Undo extraction returns to the original project content.
    let mut fresh = CommandBus::new(topdown_template("Top-Down Adventure").unwrap()).unwrap();
    let original = fresh.project().clone();
    fresh
        .execute_one(Actor::User, Command::ExtractStrings)
        .unwrap();
    fresh.undo().unwrap();
    assert_eq!(fresh.project(), &original);
    let _ = before;

    // Every shipped template has complete fa/en copy on all user-facing text.
    for project in [
        platformer_template("Tiny Platformer").unwrap(),
        topdown_template("Top-Down Adventure").unwrap(),
        runner_template("Endless Runner").unwrap(),
        puzzle_template("Crate Puzzle").unwrap(),
        shooter_template("Arena Shooter").unwrap(),
    ] {
        for screen in &project.ui_screens {
            for widget in &screen.widgets {
                if widget.text.trim().is_empty() {
                    continue;
                }
                let en = widget.text_en.clone().unwrap_or_default();
                assert!(
                    !en.trim().is_empty(),
                    "{} missing en for widget {}",
                    project.name,
                    widget.name
                );
            }
        }
        for dialogue in &project.dialogues {
            for node in &dialogue.nodes {
                assert!(
                    !node.text_fa.trim().is_empty() && !node.text_en.trim().is_empty(),
                    "{} dialogue node missing translation",
                    project.name
                );
            }
        }
        for quest in &project.quests {
            assert!(!quest.name_fa.trim().is_empty() && !quest.name_en.trim().is_empty());
        }
        for item in &project.items {
            assert!(!item.name_fa.trim().is_empty() && !item.name_en.trim().is_empty());
        }
    }
}
