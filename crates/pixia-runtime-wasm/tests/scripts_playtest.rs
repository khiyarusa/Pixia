//! Stage 19 playtests: direct-code script hooks emit deterministic trigger
//! events from the Rust engine, and typed script actions apply through the
//! same BehaviourAction machinery as cards (variables, events, validation).
use pixia_commands::{Actor, Command, CommandBus};
use pixia_ir::{deserialize_project, Behaviour, BehaviourScript, Id, VariableOp};
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    deserialize_project(include_str!("../../../templates/platformer/project.json"))
        .expect("template project deserializes")
}

fn variable_id(project: &pixia_ir::Project, name: &str) -> Id {
    project
        .variables
        .iter()
        .find(|variable| variable.name == name)
        .map(|variable| variable.id)
        .expect("variable exists")
}

fn project_with_script() -> (pixia_ir::Project, Id) {
    let base = template_project();
    let mut bus = CommandBus::new(base).unwrap();
    let id = Id(bus.project().next_id);
    let behaviour = Behaviour {
        id,
        name: "Scripted rule".into(),
        owner: None,
        cards: Vec::new(),
        script: Some(BehaviourScript::js(
            "game.on('update', () => game.variables.add('coins', 0));",
        )),
    };
    bus.execute_one(Actor::User, Command::AttachBehaviour { behaviour })
        .unwrap();
    (bus.project().clone(), id)
}

#[test]
fn script_behaviour_receives_start_then_update_and_event_triggers() {
    let (project, behaviour_id) = project_with_script();
    let coins = variable_id(&project, "coins");
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();

    let start: serde_json::Value = serde_json::from_str(&engine.take_script_events_json()).unwrap();
    let start_events = start.as_array().unwrap();
    assert!(start_events.iter().any(|event| {
        event["behaviour"].as_u64() == Some(behaviour_id.raw())
            && event["trigger"]["type"] == "onStart"
    }));

    let _ = engine.step();
    let update: serde_json::Value =
        serde_json::from_str(&engine.take_script_events_json()).unwrap();
    assert!(update.as_array().unwrap().iter().any(|event| {
        event["behaviour"].as_u64() == Some(behaviour_id.raw())
            && event["trigger"]["type"] == "onUpdate"
    }));

    let actions = serde_json::json!([
        {
            "behaviour": behaviour_id.raw(),
            "action": {
                "type": "changeVariable",
                "variable": coins.raw(),
                "op": VariableOp::Add.as_str(),
                "value": 2.0
            }
        },
        {
            "behaviour": behaviour_id.raw(),
            "action": { "type": "broadcastEvent", "name": "ping" }
        }
    ]);
    assert_eq!(engine.apply_script_actions(&actions.to_string()), 2);
    let parsed: serde_json::Value = serde_json::from_str(&engine.variables_json()).unwrap();
    let coins_value = parsed["variables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "coins")
        .and_then(|item| item["value"].as_f64())
        .unwrap_or(-1.0);
    assert!((coins_value - 2.0).abs() < 1e-6, "coins={coins_value}");

    // Draining script actions runs queued triggers: variable change + event.
    let triggered_json = engine.take_script_events_json();
    let triggered: serde_json::Value = serde_json::from_str(&triggered_json).unwrap();
    let events = triggered.as_array().unwrap();
    assert!(events.iter().any(|event| {
        event["trigger"]["type"] == "onVariableChanged"
            && event["trigger"]["variable"].as_u64() == Some(coins.raw())
    }));
    assert!(events
        .iter()
        .any(|event| event["trigger"]["type"] == "onEvent" && event["trigger"]["name"] == "ping"));

    // Deterministic across identical runs (same trigger stream, same values).
    let (_c2, mut other) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    let _ = other.take_script_events_json();
    let _ = other.step();
    let _ = other.take_script_events_json();
    assert_eq!(other.apply_script_actions(&actions.to_string()), 2);
    assert_eq!(other.tick_hash(), engine.tick_hash());
    assert_eq!(other.take_script_events_json(), triggered_json);
}

#[test]
fn script_actions_reject_bad_json_unknown_or_scriptless_behaviours() {
    let base = template_project();
    let mut engine = RuntimeEngine::compile_and_start(&base, &[], Some(7))
        .unwrap()
        .1;
    let coins = variable_id(&base, "coins");
    let before = engine.variables_json();
    assert_eq!(engine.apply_script_actions("not json"), 0);
    let unknown = serde_json::json!([{
        "behaviour": 9999,
        "action": { "type": "changeVariable", "variable": coins.raw(), "op": "add", "value": 5.0 }
    }]);
    assert_eq!(engine.apply_script_actions(&unknown.to_string()), 0);
    // A behaviour without a script cannot be driven by script actions.
    let mut bus = CommandBus::new(base.clone()).unwrap();
    let id = Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::AttachBehaviour {
            behaviour: Behaviour {
                id,
                name: "Cards only".into(),
                owner: None,
                cards: Vec::new(),
                script: None,
            },
        },
    )
    .unwrap();
    let mut engine = RuntimeEngine::compile_and_start(bus.project(), &[], Some(7))
        .unwrap()
        .1;
    let no_script = serde_json::json!([{
        "behaviour": id.raw(),
        "action": { "type": "changeVariable", "variable": coins.raw(), "op": "add", "value": 5.0 }
    }]);
    assert_eq!(engine.apply_script_actions(&no_script.to_string()), 0);
    assert_eq!(engine.variables_json(), before);
}

#[test]
fn compiling_ts_script_bakes_stripped_js_and_rejects_enum() {
    let base = template_project();
    let mut bus = CommandBus::new(base).unwrap();
    let id = Id(bus.project().next_id);
    bus.execute_one(
        Actor::User,
        Command::AttachBehaviour {
            behaviour: Behaviour {
                id,
                name: "Typed".into(),
                owner: None,
                cards: Vec::new(),
                script: Some(BehaviourScript::new(
                    pixia_ir::ScriptLanguage::Ts,
                    "const gain: number = 2;\ngame.on('start', (ctx: EventCtx): void => { game.variables.add('coins', gain); });\n",
                )),
            },
        },
    )
    .unwrap();
    let bundle = pixia_compiler::compile(bus.project()).unwrap();
    let script = bundle
        .data
        .behaviours
        .iter()
        .find(|behaviour| behaviour.id == id)
        .and_then(|behaviour| behaviour.script.as_ref())
        .expect("script baked");
    assert_eq!(script.language, pixia_ir::ScriptLanguage::Ts);
    assert_eq!(script.api_version, pixia_ir::GAME_API_VERSION);
    assert!(!script.code.contains(": number"));
    assert!(!script.code.contains("EventCtx"));
    let tight: String = script.code.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(tight.contains("constgain=2;"), "{}", script.code);
    assert_eq!(bundle.data.game_api_version, pixia_ir::GAME_API_VERSION);

    let mut bad = bus.project().clone();
    let behaviour = bad
        .behaviours
        .iter_mut()
        .find(|item| item.id == id)
        .unwrap();
    behaviour.script = Some(BehaviourScript::new(
        pixia_ir::ScriptLanguage::Ts,
        "enum Mode { A, B }",
    ));
    let error = pixia_compiler::compile(&bad).unwrap_err().to_string();
    assert!(error.contains("enum"), "{error}");
}
