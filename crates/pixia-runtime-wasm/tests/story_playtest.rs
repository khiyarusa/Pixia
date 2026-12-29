//! Stage 27 story playtests: facing NPC prompt, branching dialogue with
//! conditions/typewriter payload, quest completion rewards via variables,
//! item grant/use/equip, determinism and stage 28 save contract round-trip.
use pixia_commands::starter_project;
use pixia_ir::{
    Body, Component, Dialogue, DialogueChoice, DialogueCondition, DialogueEffect, DialogueNode,
    Entity, Id, ItemDef, ItemKind, Npc, Project, Quest, QuestStep, Tag, TopDownMotor, Transform,
    Variable, VariableValue,
};
use pixia_physics::{ACTION_LEFT, ACTION_RIGHT};
use pixia_runtime_wasm::RuntimeEngine;

fn add_var(project: &mut Project, name: &str) -> Id {
    let id = project.allocate_id();
    project
        .variables
        .push(Variable::global(id, name, VariableValue::Number(0.0)));
    id
}

fn story_project() -> Project {
    let mut project = starter_project("Story Playtest");
    project.scenes[0].size.width = 960;
    project.scenes[0].size.height = 540;
    let keys = add_var(&mut project, "keys");
    let rewards = add_var(&mut project, "rewards");
    let charge = add_var(&mut project, "charge");

    let potion = project.allocate_id();
    project.items.push(ItemDef {
        id: potion,
        name_fa: "معجون نیرو".into(),
        name_en: "Energy Potion".into(),
        description_fa: "نیرو می‌ده".into(),
        description_en: "Adds charge".into(),
        kind: ItemKind::Consumable,
        stack_max: 5,
        use_variable: Some(charge),
        use_amount: 5.0,
    });
    let blade = project.allocate_id();
    project.items.push(ItemDef {
        id: blade,
        name_fa: "شمشیر".into(),
        name_en: "Blade".into(),
        description_fa: "قابل تجهیز".into(),
        description_en: "Equippable".into(),
        kind: ItemKind::Equip,
        stack_max: 1,
        use_variable: None,
        use_amount: 0.0,
    });
    let seal = project.allocate_id();
    project.items.push(ItemDef {
        id: seal,
        name_fa: "مهر".into(),
        name_en: "Seal".into(),
        description_fa: "کلید".into(),
        description_en: "Key item".into(),
        kind: ItemKind::Key,
        stack_max: 1,
        use_variable: None,
        use_amount: 0.0,
    });
    let quest_id = project.allocate_id();
    project.quests.push(Quest {
        id: quest_id,
        name_fa: "کلید دره".into(),
        name_en: "Grove Key".into(),
        steps: vec![QuestStep {
            text_fa: "کلید رو پیدا کن".into(),
            text_en: "Find the key".into(),
            variable: keys,
            target: 1.0,
        }],
        reward_variable: rewards,
        reward_amount: 50.0,
        reward_item: Some(potion),
        reward_item_count: 1,
    });
    let dialogue_id = project.allocate_id();
    let hello_id = project.allocate_id();
    let take_id = project.allocate_id();
    let key_id = project.allocate_id();
    let pass_id = project.allocate_id();
    let quest_node_id = project.allocate_id();
    let quest_choice_id = project.allocate_id();
    let thanks_node_id = project.allocate_id();
    let thanks_choice_id = project.allocate_id();
    project.dialogues.push(Dialogue {
        id: dialogue_id,
        name: "Elder".into(),
        start: Some(hello_id),
        nodes: vec![
            DialogueNode {
                id: hello_id,
                speaker: "Elder".into(),
                text_fa: "سلام مسافر! کلید چمن‌زار رو پیدا کن.".into(),
                text_en: "Hello, traveler! Find the Grove key.".into(),
                choices: vec![
                    DialogueChoice {
                        id: take_id,
                        text_fa: "قبول می‌کنم".into(),
                        text_en: "I'll take it".into(),
                        next: Some(quest_node_id),
                        condition: None,
                        effects: vec![
                            DialogueEffect::StartQuest { quest: quest_id },
                            DialogueEffect::GiveItem {
                                item: potion,
                                count: 2,
                            },
                            DialogueEffect::GiveItem {
                                item: blade,
                                count: 1,
                            },
                        ],
                    },
                    DialogueChoice {
                        id: key_id,
                        text_fa: "کلید رو آوردم".into(),
                        text_en: "I found the key".into(),
                        next: Some(thanks_node_id),
                        condition: Some(DialogueCondition::VariableAtLeast {
                            variable: keys,
                            at_least: 1.0,
                        }),
                        effects: vec![
                            DialogueEffect::CompleteQuest { quest: quest_id },
                            DialogueEffect::GiveItem {
                                item: seal,
                                count: 1,
                            },
                        ],
                    },
                    DialogueChoice {
                        id: pass_id,
                        text_fa: "رد می‌شم".into(),
                        text_en: "Just passing".into(),
                        next: None,
                        condition: None,
                        effects: Vec::new(),
                    },
                ],
                next: None,
            },
            DialogueNode {
                id: quest_node_id,
                speaker: "Elder".into(),
                text_fa: "کلید سمت راسته.".into(),
                text_en: "The key is to the right.".into(),
                choices: vec![DialogueChoice {
                    id: quest_choice_id,
                    text_fa: "باشه".into(),
                    text_en: "Okay".into(),
                    next: Some(thanks_node_id),
                    condition: None,
                    effects: Vec::new(),
                }],
                next: None,
            },
            DialogueNode {
                id: thanks_node_id,
                speaker: "Elder".into(),
                text_fa: "آفرین!".into(),
                text_en: "Well done!".into(),
                choices: vec![DialogueChoice {
                    id: thanks_choice_id,
                    text_fa: "ممنون".into(),
                    text_en: "Thanks".into(),
                    next: None,
                    condition: None,
                    effects: Vec::new(),
                }],
                next: None,
            },
        ],
    });

    let hero = project.allocate_id();
    let mut hero_entity = Entity::new(
        hero,
        "Hero",
        Transform {
            x: 120.0,
            y: 240.0,
            ..Transform::default()
        },
    );
    hero_entity
        .components
        .push(Component::Body(Body::default()));
    hero_entity
        .components
        .push(Component::TopDownMotor(TopDownMotor::default()));
    hero_entity.components.push(Component::Tag(Tag {
        tags: vec!["player".into()],
    }));
    hero_entity
        .components
        .sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(hero_entity);

    let npc_id = project.allocate_id();
    let mut npc_entity = Entity::new(
        npc_id,
        "Elder",
        Transform {
            x: 220.0,
            y: 240.0,
            ..Transform::default()
        },
    );
    npc_entity.components.push(Component::Body(Body {
        width: 32.0,
        height: 32.0,
        trigger: true,
        ..Body::default()
    }));
    npc_entity.components.push(Component::Npc(Npc {
        dialogue: dialogue_id,
        prompt_fa: "صحبت کن".into(),
        prompt_en: "Talk".into(),
        range: 140.0,
    }));
    npc_entity
        .components
        .sort_by_key(|component| component.kind());
    project.scenes[0].entities.push(npc_entity);
    project
}

fn var_index(engine: &RuntimeEngine, name: &str) -> usize {
    engine
        .data()
        .variables
        .iter()
        .position(|variable| variable.name == name)
        .unwrap_or_else(|| panic!("variable {name} missing"))
}

fn story(engine: &RuntimeEngine) -> serde_json::Value {
    serde_json::from_str(&engine.story_state_json()).expect("story json")
}

#[test]
fn talk_choose_quest_completes_and_item_granted_used_equipped() {
    let project = story_project();
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();

    // Facing prompt + facing logic.
    let initial = story(&engine);
    assert!(initial["prompt"].is_object());
    assert_eq!(
        initial["prompt"]["npcId"].as_u64(),
        Some(project.scenes[0].entities.last().unwrap().id.raw())
    );
    // Turn left: prompt disappears and interact does nothing.
    engine.set_input(ACTION_LEFT);
    engine.step();
    assert!(story(&engine)["prompt"].is_null());
    assert_eq!(engine.interact(), 0);
    // Turn back right: prompt returns.
    engine.set_input(ACTION_RIGHT);
    for _ in 0..6 {
        engine.step();
    }
    engine.set_input(0);
    assert!(story(&engine)["prompt"].is_object());
    assert_eq!(engine.interact(), 1);

    let open = story(&engine);
    assert_eq!(open["dialogue"]["speaker"], "Elder");
    assert_eq!(
        open["dialogue"]["textFa"],
        "سلام مسافر! کلید چمن‌زار رو پیدا کن."
    );
    // Condition choice is hidden while keys == 0.
    assert_eq!(open["dialogue"]["choices"].as_array().unwrap().len(), 2);

    // Choose "I'll take it" (original index 0): quest active + items granted.
    assert_eq!(engine.dialogue_choose(0), 1);
    let after_take = story(&engine);
    assert_eq!(after_take["dialogue"]["textEn"], "The key is to the right.");
    assert_eq!(after_take["quests"][0]["state"], "active");
    assert_eq!(after_take["inventory"][0]["count"], 2);
    assert_eq!(after_take["inventory"][1]["count"], 1);
    assert_eq!(after_take["inventory"][2]["count"], 0);
    assert_eq!(engine.variable_count(), engine.data().variables.len());

    // Finish dialogue branch.
    assert_eq!(engine.dialogue_choose(0), 1);
    assert_eq!(engine.dialogue_choose(0), 1);
    assert!(story(&engine)["dialogue"].is_null());

    // Use potion: count decreases and charge variable increases.
    let charge_idx = var_index(&engine, "charge");
    assert_eq!(engine.item_use(0), 1);
    assert!((engine.variable_value(charge_idx) - 5.0).abs() < 0.001);
    assert_eq!(story(&engine)["inventory"][0]["count"], 1);
    // Equip blade toggles, key items cannot be used or equipped.
    assert_eq!(engine.item_equip(1), 1);
    assert_eq!(story(&engine)["inventory"][1]["equipped"], true);
    assert_eq!(engine.item_equip(1), 1);
    assert_eq!(story(&engine)["inventory"][1]["equipped"], false);
    assert_eq!(engine.item_use(2), 0);
    assert_eq!(engine.item_equip(2), 0);

    // Collecting the key completes the quest and pays variable + item rewards.
    let keys_idx = var_index(&engine, "keys");
    let rewards_idx = var_index(&engine, "rewards");
    engine.set_variable_number(keys_idx as u32, 1.0);
    engine.step();
    let done = story(&engine);
    assert_eq!(done["quests"][0]["state"], "done");
    assert!((engine.variable_value(rewards_idx) - 50.0).abs() < 0.001);
    assert_eq!(
        done["inventory"][0]["count"], 2,
        "reward potion granted once"
    );

    // Talking again shows the conditional choice; it grants the seal.
    engine.set_input(0);
    assert!(story(&engine)["prompt"].is_object());
    assert_eq!(engine.interact(), 1);
    let again = story(&engine);
    assert_eq!(again["dialogue"]["choices"].as_array().unwrap().len(), 3);
    assert!(again["dialogue"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|choice| choice["index"] == 1));
    assert_eq!(engine.dialogue_choose(1), 1);
    assert_eq!(story(&engine)["dialogue"]["textEn"], "Well done!");
    assert_eq!(engine.dialogue_choose(0), 1);
    let final_state = story(&engine);
    assert!(final_state["dialogue"].is_null());
    assert_eq!(final_state["inventory"][2]["count"], 1);
    assert_eq!(
        final_state["inventory"][0]["count"], 2,
        "rewards never double-pay"
    );
}

#[test]
fn dialogue_condition_blocks_locked_choice_and_determinism_holds() {
    let project = story_project();
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(11)).unwrap();
    assert_eq!(engine.interact(), 1);
    // Index 1 is the condition-gated "I found the key" choice while keys == 0.
    assert_eq!(engine.dialogue_choose(1), 0);
    assert_eq!(
        story(&engine)["dialogue"]["textEn"],
        "Hello, traveler! Find the Grove key."
    );
    assert_eq!(engine.dialogue_choose(2), 1);
    assert!(story(&engine)["dialogue"].is_null());

    let run = |seed: u64| {
        let (_compiled, mut e) =
            RuntimeEngine::compile_and_start(&project, &[], Some(seed)).unwrap();
        e.interact();
        e.dialogue_choose(0);
        e.dialogue_choose(0);
        e.item_use(0);
        e.item_equip(1);
        e.dialogue_choose(0);
        e.set_input(ACTION_RIGHT);
        e.step();
        (e.tick_hash(), e.story_state_json(), e.export_story_state())
    };
    let a = run(23);
    let b = run(23);
    assert_eq!(a, b);
}

#[test]
fn save_contract_round_trips_quest_and_inventory_state() {
    let project = story_project();
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(5)).unwrap();
    engine.interact();
    engine.dialogue_choose(0);
    engine.dialogue_choose(0);
    engine.item_use(0);
    engine.item_equip(1);
    engine.dialogue_choose(0);
    let keys_idx = var_index(&engine, "keys");
    engine.set_variable_number(keys_idx as u32, 1.0);
    engine.step();
    let saved_json = engine.export_story_state();
    let saved_story = engine.story_state_json();

    let (_compiled2, mut restored) =
        RuntimeEngine::compile_and_start(&project, &[], Some(5)).unwrap();
    assert!(!restored.import_story_state("{not json"));
    assert!(restored.import_story_state(&saved_json));
    assert_eq!(restored.story_state_json(), saved_story);
    assert_eq!(restored.export_story_state(), saved_json);
    let restored_json = story(&restored);
    assert_eq!(restored_json["quests"][0]["state"], "done");
    assert_eq!(restored_json["inventory"][0]["count"], 2);
    assert_eq!(restored_json["inventory"][1]["equipped"], true);
}
