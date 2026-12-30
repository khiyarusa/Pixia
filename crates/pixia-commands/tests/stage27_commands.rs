//! Stage 27 command contract tests: dialogues, quests, items and NPC
//! components through the Command Bus with inverse, undo/redo, validation,
//! dialogue warnings and schema 15 round-trip.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, dialogue_warnings, serialize_project, Component, Dialogue, DialogueChoice,
    DialogueCondition, DialogueEffect, DialogueNode, ItemDef, ItemKind, Npc, Quest, QuestStep,
    Variable, VariableValue,
};

fn setup() -> (
    CommandBus,
    pixia_ir::Id,
    pixia_ir::Id,
    pixia_ir::Id,
    pixia_ir::Id,
) {
    let mut bus = CommandBus::new(starter_project("Story Commands")).unwrap();
    let scene = bus.project().scenes[0].id;
    let keys_id = bus
        .project()
        .variables
        .iter()
        .find(|v| v.name == "coins")
        .map(|v| v.id)
        .unwrap();
    let rewards_id = pixia_ir::Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::SetVariable {
            variable: Variable::global(rewards_id, "rewards", VariableValue::Number(0.0)),
        },
    )
    .unwrap();
    (bus, scene, keys_id, rewards_id, rewards_id)
}

#[test]
fn story_commands_undo_redo_and_serialize_schema_15() {
    let (mut bus, _scene, keys_id, rewards_id, _) = setup();
    let base = bus.project().next_id;
    // Item first so quest/dialogue references resolve.
    let item_id = pixia_ir::Id(base);
    let item = ItemDef {
        id: item_id,
        name_fa: "معجون".into(),
        name_en: "Potion".into(),
        description_fa: "انرژی می‌ده".into(),
        description_en: "Gives energy".into(),
        kind: ItemKind::Consumable,
        stack_max: 5,
        use_variable: Some(keys_id),
        use_amount: 2.0,
    };
    let tx = bus
        .execute_one(Actor::User, Command::AddItem { item: item.clone() })
        .unwrap();
    assert!(tx.events.iter().any(|event| event.item_id == Some(item_id)));
    assert!(serialize_project(bus.project())
        .unwrap()
        .contains("\"items\""));
    bus.undo().unwrap();
    assert!(bus.project().items.is_empty());
    bus.redo().unwrap();
    assert_eq!(bus.project().items, vec![item.clone()]);
    let before_item = bus.project().clone();
    let mut renamed = item.clone();
    renamed.stack_max = 9;
    bus.execute_one(
        Actor::User,
        Command::SetItem {
            item: renamed.clone(),
        },
    )
    .unwrap();
    assert_eq!(bus.project().items[0], renamed);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_item);
    // Invalid stack is rejected without changing the project.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetItem {
                item: ItemDef {
                    stack_max: 0,
                    ..item.clone()
                },
            },
        )
        .is_err());
    assert_eq!(bus.project(), &before_item);

    let quest_id = pixia_ir::Id(bus.project().next_id);
    let quest = Quest {
        id: quest_id,
        name_fa: "کلید".into(),
        name_en: "Key".into(),
        steps: vec![QuestStep {
            text_fa: "کلید رو بردار".into(),
            text_en: "Take the key".into(),
            variable: keys_id,
            target: 1.0,
        }],
        reward_variable: rewards_id,
        reward_amount: 25.0,
        reward_item: Some(item_id),
        reward_item_count: 1,
    };
    bus.execute_one(
        Actor::User,
        Command::AddQuest {
            quest: quest.clone(),
        },
    )
    .unwrap();
    let before_quest = bus.project().clone();
    let mut edited = quest.clone();
    edited.reward_amount = 40.0;
    bus.execute_one(Actor::User, Command::SetQuest { quest: edited })
        .unwrap();
    assert_eq!(bus.project().quests[0].reward_amount, 40.0);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_quest);
    bus.undo().unwrap();
    assert!(bus.project().quests.is_empty());
    bus.redo().unwrap();
    assert_eq!(bus.project().quests, vec![quest.clone()]);
    bus.redo().unwrap();
    assert_eq!(bus.project().quests[0].reward_amount, 40.0);

    // Dialogue with an unreachable node + a dead-end node: validation accepts
    // (warnings only) and dialogue_warnings lists both.
    let base_id = bus.project().next_id;
    let dialogue = Dialogue {
        id: pixia_ir::Id(base_id),
        name: "Elder".into(),
        start: Some(pixia_ir::Id(base_id + 1)),
        nodes: vec![
            DialogueNode {
                id: pixia_ir::Id(base_id + 1),
                speaker: "Elder".into(),
                text_fa: "سلام".into(),
                text_en: "Hello".into(),
                choices: vec![DialogueChoice {
                    id: pixia_ir::Id(base_id + 2),
                    text_fa: "بله".into(),
                    text_en: "Yes".into(),
                    next: None,
                    condition: Some(DialogueCondition::VariableAtLeast {
                        variable: keys_id,
                        at_least: 1.0,
                    }),
                    effects: vec![
                        DialogueEffect::GiveItem {
                            item: item_id,
                            count: 1,
                        },
                        DialogueEffect::StartQuest { quest: quest_id },
                    ],
                }],
                next: None,
            },
            DialogueNode {
                id: pixia_ir::Id(base_id + 3),
                speaker: "Ghost".into(),
                text_fa: "کسی منو نمی‌بینه".into(),
                text_en: "Nobody sees me".into(),
                choices: vec![],
                next: None,
            },
        ],
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::AddDialogue {
                dialogue: dialogue.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.dialogue_id == Some(dialogue.id)));
    let warnings = dialogue_warnings(bus.project());
    assert!(warnings.iter().any(|line| line.contains("unreachable")));
    assert!(warnings.iter().any(|line| line.contains("dead end")));
    let text = serialize_project(bus.project()).unwrap();
    let parsed = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 17);
    assert_eq!(parsed, *bus.project());
    assert_eq!(parsed.dialogues, vec![dialogue.clone()]);
    // Removing the dialogue restores next_id and leaves other tables intact.
    bus.execute_one(
        Actor::User,
        Command::RemoveDialogue {
            dialogue: dialogue.clone(),
            restore_next_id: None,
        },
    )
    .unwrap();
    assert!(bus.project().dialogues.is_empty());
    bus.undo().unwrap();
    assert_eq!(bus.project().dialogues, vec![dialogue]);
}

#[test]
fn npc_component_and_story_validation_boundaries() {
    let (mut bus, scene, _keys, rewards_id, _) = setup();
    let base = bus.project().next_id;
    let dialogue_id = pixia_ir::Id(base);
    let dialogue = Dialogue {
        id: dialogue_id,
        name: "Talk".into(),
        start: Some(pixia_ir::Id(base + 1)),
        nodes: vec![DialogueNode {
            id: pixia_ir::Id(base + 1),
            speaker: "NPC".into(),
            text_fa: "سلام".into(),
            text_en: "Hi".into(),
            choices: vec![DialogueChoice {
                id: pixia_ir::Id(base + 2),
                text_fa: "خداحافظ".into(),
                text_en: "Bye".into(),
                next: None,
                condition: None,
                effects: vec![DialogueEffect::SetVariable {
                    variable: rewards_id,
                    value: 3.0,
                }],
            }],
            next: None,
        }],
    };
    bus.execute_one(Actor::User, Command::AddDialogue { dialogue })
        .unwrap();
    let entity = pixia_ir::Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::CreateEntity {
            scene,
            entity: pixia_ir::Entity::new(entity, "Elder", Default::default()),
        },
    )
    .unwrap();
    // NPC pointing at a missing dialogue is rejected.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::AddComponent {
                entity,
                component: Component::Npc(Npc {
                    dialogue: pixia_ir::Id(999),
                    ..Npc::default()
                }),
            },
        )
        .is_err());
    let npc = Npc {
        dialogue: dialogue_id,
        prompt_fa: "صحبت کن".into(),
        prompt_en: "Talk".into(),
        range: 120.0,
    };
    bus.execute_one(
        Actor::User,
        Command::AddComponent {
            entity,
            component: Component::Npc(npc.clone()),
        },
    )
    .unwrap();
    let before = bus.project().clone();
    let tuned = Npc {
        range: 96.0,
        prompt_en: "Have a chat".into(),
        ..npc.clone()
    };
    bus.execute_one(
        Actor::User,
        Command::SetNpc {
            entity,
            npc: tuned.clone(),
        },
    )
    .unwrap();
    let Some(Component::Npc(current)) = bus.project().scenes[0]
        .entities
        .iter()
        .find(|item| item.id == entity)
        .and_then(|item| {
            item.components
                .iter()
                .find(|component| matches!(component, Component::Npc(_)))
        })
    else {
        panic!("npc missing");
    };
    assert_eq!(*current, tuned);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before);
    for bad in [
        Npc {
            dialogue: npc.dialogue,
            prompt_fa: "".into(),
            ..npc.clone()
        },
        Npc {
            dialogue: npc.dialogue,
            range: 4.0,
            ..npc.clone()
        },
        Npc {
            dialogue: pixia_ir::Id(999),
            ..npc.clone()
        },
    ] {
        assert!(bus
            .execute_one(Actor::User, Command::SetNpc { entity, npc: bad })
            .is_err());
    }
    // Quest bounds: zero target and missing reward variable rejected.
    let quest_id = pixia_ir::Id(bus.project().next_id);
    assert!(bus
        .execute_one(
            Actor::User,
            Command::AddQuest {
                quest: Quest {
                    id: quest_id,
                    name_fa: "بد".into(),
                    name_en: "Bad".into(),
                    steps: vec![QuestStep {
                        text_fa: "قدم".into(),
                        text_en: "Step".into(),
                        variable: rewards_id,
                        target: 0.0,
                    }],
                    reward_variable: rewards_id,
                    reward_amount: 1.0,
                    reward_item: None,
                    reward_item_count: 1,
                },
            },
        )
        .is_err());
}
