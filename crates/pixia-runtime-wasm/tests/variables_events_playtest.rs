//! Stage 18 playtests: persistent/list variables, math + deterministic random
//! changes, OnVariableChanged / OnEvent / OnTimer triggers, Wait sequencing,
//! TweenTo and Spawn with deterministic spread across replay runs.
use pixia_commands::{Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger, Id, Variable,
    VariableOp, VariableScope, VariableValue,
};
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    deserialize_project(include_str!("../../../templates/platformer/project.json"))
        .expect("template project deserializes")
}

fn find_variable(engine: &RuntimeEngine, name: &str) -> f64 {
    let parsed: serde_json::Value = serde_json::from_str(&engine.variables_json()).unwrap();
    parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == name)
        .map(|item| item["value"].as_f64().unwrap_or(0.0))
        .unwrap_or(-1.0)
}

fn setup_project() -> (pixia_ir::Project, Id, Id, Id, Id, Id) {
    let mut bus = CommandBus::new(template_project()).unwrap();
    let project = bus.project().clone();
    let next = project.next_id;
    let quest = Id(next);
    let score = Id(next + 1);
    let hits = Id(next + 2);
    let flag = Id(next + 3);
    let vars = vec![
        Variable {
            id: quest,
            name: "quest".into(),
            scope: VariableScope::Global,
            value: VariableValue::Number(0.0),
            persistent: true,
        },
        Variable {
            id: score,
            name: "score".into(),
            scope: VariableScope::Global,
            value: VariableValue::Number(0.0),
            persistent: false,
        },
        Variable {
            id: hits,
            name: "hits".into(),
            scope: VariableScope::Global,
            value: VariableValue::Number(0.0),
            persistent: true,
        },
        Variable {
            id: flag,
            name: "flag".into(),
            scope: VariableScope::Global,
            value: VariableValue::Bool(false),
            persistent: false,
        },
        Variable {
            id: Id(next + 4),
            name: "items".into(),
            scope: VariableScope::Global,
            value: VariableValue::List(vec![1.0, 2.5, 3.0]),
            persistent: true,
        },
        Variable {
            id: Id(next + 5),
            name: "title".into(),
            scope: VariableScope::Global,
            value: VariableValue::Text("سلام".into()),
            persistent: false,
        },
    ];
    let commands: Vec<Command> = vars
        .into_iter()
        .map(|variable| Command::SetVariable { variable })
        .collect();
    bus.execute(Actor::User, commands).unwrap();
    let project = bus.project().clone();
    let hero = project.scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Hero")
        .unwrap()
        .id;
    let coin = project.scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Coin 1")
        .unwrap()
        .id;
    let behaviour_id = Id(bus.project().next_id);
    let cards = vec![
        BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::Wait { seconds: 0.5 },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::ChangeVariable {
                variable: quest,
                op: VariableOp::Set,
                value: 3.0,
                value_max: None,
            },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnVariableChanged { variable: quest },
            action: BehaviourAction::ChangeVariable {
                variable: score,
                op: VariableOp::Add,
                value: 7.0,
                value_max: None,
            },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnVariableChanged { variable: quest },
            action: BehaviourAction::BroadcastEvent {
                name: "quest-done".into(),
            },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnEvent {
                name: "quest-done".into(),
            },
            action: BehaviourAction::ChangeVariable {
                variable: score,
                op: VariableOp::Random,
                value: 10.0,
                value_max: Some(10.0),
            },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnTimer { seconds: 1.0 },
            action: BehaviourAction::Spawn {
                entity: coin,
                x: 300.0,
                y: 200.0,
                spread: 40.0,
            },
        },
        BehaviourCard {
            trigger: BehaviourTrigger::OnTimer { seconds: 1.0 },
            action: BehaviourAction::ChangeVariable {
                variable: hits,
                op: VariableOp::Add,
                value: 1.0,
                value_max: None,
            },
        },
    ];
    bus.execute_one(
        Actor::User,
        Command::AttachBehaviour {
            behaviour: Behaviour {
                id: behaviour_id,
                name: "Stage 18 rules".into(),
                owner: None,
                cards,
                script: None,
            },
        },
    )
    .unwrap();
    let tween_id = Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::AttachBehaviour {
            behaviour: Behaviour {
                id: tween_id,
                name: "Glide".into(),
                owner: Some(hero),
                cards: vec![BehaviourCard {
                    trigger: BehaviourTrigger::OnTimer { seconds: 0.25 },
                    action: BehaviourAction::TweenTo {
                        x: 260.0,
                        y: 300.0,
                        duration: 0.5,
                    },
                }],
                script: None,
            },
        },
    )
    .unwrap();
    let project = bus.project().clone();
    project.validate().unwrap();
    (project, hero, coin, quest, score, hits)
}

type TraceRow = (f64, f64, f64, f64, f32, f32);

fn run_trace() -> (Vec<TraceRow>, Id) {
    let (project, _hero, coin, _q, _s, _h) = setup_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    let mut trace = Vec::new();
    for tick in 1..=80u32 {
        engine.set_input(0);
        engine.step();
        let state = engine.state_floats();
        let hero_x = state[1];
        let hero_y = state[2];
        let coin_index = project.scenes[0]
            .entities
            .iter()
            .position(|entity| entity.id == coin)
            .unwrap();
        let offset = coin_index * 8;
        let coin_x = state[offset + 1];
        let coin_y = state[offset + 2];
        if tick % 10 == 0 || tick == 29 || tick == 30 || tick == 31 || tick == 59 || tick == 60 {
            trace.push((
                find_variable(&engine, "quest"),
                find_variable(&engine, "score"),
                find_variable(&engine, "hits"),
                f64::from(tick),
                hero_x,
                hero_y,
            ));
            if tick >= 60 {
                trace.push((
                    f64::from(coin_x),
                    f64::from(coin_y),
                    0.0,
                    0.0,
                    coin_x,
                    coin_y,
                ));
            }
        }
    }
    (trace, coin)
}

#[test]
fn wait_variable_events_timer_spawn_tween_are_deterministic() {
    let (project, _hero, coin, _q, _s, _h) = setup_project();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(find_variable(&engine, "quest"), 0.0);
    for _ in 0..29 {
        engine.set_input(0);
        engine.step();
    }
    assert_eq!(
        find_variable(&engine, "quest"),
        0.0,
        "Wait delays quest change"
    );
    engine.step();
    assert_eq!(find_variable(&engine, "quest"), 3.0);
    assert_eq!(find_variable(&engine, "score"), 10.0);
    for _ in 0..29 {
        engine.step();
    }
    assert_eq!(
        find_variable(&engine, "hits"),
        0.0,
        "OnTimer has not rung yet"
    );
    engine.step();
    assert_eq!(find_variable(&engine, "hits"), 1.0);
    engine.step();
    let coin_index = project.scenes[0]
        .entities
        .iter()
        .position(|entity| entity.id == coin)
        .unwrap();
    let state = engine.state_floats();
    let coin_x = state[coin_index * 8 + 1];
    let coin_y = state[coin_index * 8 + 2];
    assert!(
        (260.0..=340.0).contains(&coin_x),
        "spawn x in spread: {coin_x}"
    );
    assert!(
        (180.0..=220.0).contains(&coin_y),
        "spawn y in spread: {coin_y}"
    );
    // Tween moved the hero to the target x region.
    let hero_x = state[1];
    assert!((hero_x - 260.0).abs() < 2.0, "tweened hero x: {hero_x}");
    // Variables JSON carries list/bool/text values and persistence metadata.
    let parsed: serde_json::Value = serde_json::from_str(&engine.variables_json()).unwrap();
    let items = parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "items")
        .unwrap();
    assert_eq!(items["type"], "list");
    assert!(items["text"].as_str().unwrap().contains("2.5"));
    let title = parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "title")
        .unwrap();
    assert_eq!(title["text"], "سلام");
    let flag = parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "flag")
        .unwrap();
    assert_eq!(flag["type"], "bool");
}

#[test]
fn random_spawn_and_simulation_replay_identical() {
    let (trace_a, _) = run_trace();
    let (trace_b, _) = run_trace();
    assert_eq!(trace_a, trace_b, "replay must be tick-identical");
}

#[test]
fn variable_commands_undo_redo_and_validation_are_total() {
    let project = template_project();
    let before = pixia_ir::serialize_project(&project).unwrap();
    let mut bus = CommandBus::new(project.clone()).unwrap();
    let id = Id(project.next_id);
    let variable = Variable {
        id,
        name: "lives".into(),
        scope: VariableScope::Global,
        value: VariableValue::List(vec![3.0, 2.0, 1.0]),
        persistent: true,
    };
    bus.execute_one(
        Actor::User,
        Command::SetVariable {
            variable: variable.clone(),
        },
    )
    .unwrap();
    let after_add = pixia_ir::serialize_project(bus.project()).unwrap();
    let added = bus.project().variables.iter().find(|v| v.id == id).unwrap();
    assert!(added.persistent);
    bus.undo().unwrap();
    assert_eq!(pixia_ir::serialize_project(bus.project()).unwrap(), before);
    bus.redo().unwrap();
    assert_eq!(
        pixia_ir::serialize_project(bus.project()).unwrap(),
        after_add
    );
    let mut updated = variable.clone();
    updated.value = VariableValue::Number(9.0);
    bus.execute_one(
        Actor::User,
        Command::SetVariable {
            variable: updated.clone(),
        },
    )
    .unwrap();
    let after_update = pixia_ir::serialize_project(bus.project()).unwrap();
    bus.undo().unwrap();
    assert_eq!(
        pixia_ir::serialize_project(bus.project()).unwrap(),
        after_add
    );
    bus.redo().unwrap();
    assert_eq!(
        pixia_ir::serialize_project(bus.project()).unwrap(),
        after_update
    );
    bus.execute_one(
        Actor::User,
        Command::RemoveVariable {
            variable: updated.clone(),
            restore_next_id: Some(project.next_id),
        },
    )
    .unwrap();
    assert!(bus.project().variables.iter().all(|v| v.id != id));
    bus.undo().unwrap();
    assert_eq!(
        pixia_ir::serialize_project(bus.project()).unwrap(),
        after_update
    );

    // Validation errors for new sentence actions.
    let mut project = template_project();
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "Bad Math".into(),
        owner: None,
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::ChangeVariable {
                variable: Id(9999),
                op: VariableOp::Add,
                value: 1.0,
                value_max: None,
            },
        }],
        script: None,
    });
    project.next_id += 1;
    assert!(project.validate().is_err());
    let mut project = template_project();
    let coins = project.variables[0].id;
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "Bad Random".into(),
        owner: None,
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::ChangeVariable {
                variable: coins,
                op: VariableOp::Random,
                value: 5.0,
                value_max: Some(2.0),
            },
        }],
        script: None,
    });
    project.next_id += 1;
    assert!(project.validate().is_err());
    let mut project = template_project();
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "Bad Timer".into(),
        owner: None,
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnTimer { seconds: -1.0 },
            action: BehaviourAction::ReachGoal,
        }],
        script: None,
    });
    project.next_id += 1;
    assert!(project.validate().is_err());
    let mut project = template_project();
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "Bad Spawn".into(),
        owner: None,
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::Spawn {
                entity: Id(9999),
                x: 0.0,
                y: 0.0,
                spread: 0.0,
            },
        }],
        script: None,
    });
    project.next_id += 1;
    assert!(project.validate().is_err());
}
