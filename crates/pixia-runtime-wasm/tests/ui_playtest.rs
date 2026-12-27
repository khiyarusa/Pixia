//! Stage 17 UI playtests: IR widget screens baked by the compiler, deterministic
//! Rust binding evaluation, engine UI actions (start/pause/resume/restart/scene/win)
//! and typed validation/undo for UI commands.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger, Id, UiAction,
    UiAnchor, UiBinding, UiScreen, UiScreenKind, UiStyle, UiWidget, UiWidgetKind,
};
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    deserialize_project(include_str!("../../../templates/platformer/project.json"))
        .expect("template project deserializes")
}

fn widget_id(project: &pixia_ir::Project, name: &str) -> Id {
    project
        .ui_screens
        .iter()
        .flat_map(|screen| screen.widgets.iter())
        .find(|widget| widget.name == name)
        .map(|widget| widget.id)
        .unwrap_or_else(|| panic!("missing widget {name}"))
}

fn bindings(engine: &RuntimeEngine) -> serde_json::Value {
    serde_json::from_str(&engine.ui_bindings_json()).expect("valid bindings JSON")
}

#[test]
fn template_ships_data_driven_ui_screens_and_baked_bindings() {
    let project = template_project();
    project.validate().unwrap();
    assert_eq!(project.ui_screens.len(), 6);
    for kind in [
        UiScreenKind::Hud,
        UiScreenKind::MainMenu,
        UiScreenKind::Pause,
        UiScreenKind::Win,
        UiScreenKind::Lose,
        UiScreenKind::Settings,
    ] {
        assert!(project.ui_screens.iter().any(|screen| screen.kind == kind));
    }
    let (compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(compiled.data.ui_screens.len(), 6);
    let state = bindings(&engine);
    assert_eq!(state["paused"], false);
    assert_eq!(state["goal"], false);
    assert_eq!(state["maxHealth"], 3.0);
    assert_eq!(state["screens"].as_array().unwrap().len(), 6);
    let hud = compiled
        .data
        .ui_screens
        .iter()
        .find(|screen| screen.kind == UiScreenKind::Hud)
        .unwrap();
    let hud_values = state["screens"]
        .as_array()
        .unwrap()
        .iter()
        .find(|screen| screen["id"] == hud.id.raw())
        .unwrap();
    let widget_value = |name: &str| -> u64 {
        hud.widgets
            .iter()
            .find(|widget| widget.name == name)
            .unwrap()
            .id
            .raw()
    };
    let hearts_id = widget_value("hearts");
    let hearts = hud_values["widgets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|widget| widget["id"] == hearts_id)
        .unwrap();
    assert_eq!(hearts["value"], 3.0);
    assert_eq!(hearts["max"], 3.0);
    let timer_id = widget_value("timer");
    let timer_text = |state: &serde_json::Value| -> String {
        state["screens"]
            .as_array()
            .unwrap()
            .iter()
            .find(|screen| screen["id"] == hud.id.raw())
            .unwrap()["widgets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|widget| widget["id"] == timer_id)
            .unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(timer_text(&state), "0:00");
    for _ in 0..130 {
        engine.set_input(0);
        engine.step();
    }
    assert_eq!(timer_text(&bindings(&engine)), "0:02");
}

#[test]
fn ui_actions_pause_resume_restart_start_and_win_are_deterministic() {
    let project = template_project();
    let start_id = widget_id(&project, "start");
    let resume_id = widget_id(&project, "resume");
    let restart_id = widget_id(&project, "restart");
    let replay_id = widget_id(&project, "replay");
    let settings_id = widget_id(&project, "settings");
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();
    assert_eq!(engine.ui_action(start_id), 7);
    assert_eq!(engine.ui_action(replay_id), 7);
    assert_eq!(engine.ui_action(settings_id), 0);
    engine.set_input(0);
    engine.step();
    let tick_before = engine.tick_count();
    assert!(engine.toggle_pause());
    assert!(engine.is_paused());
    engine.step();
    assert_eq!(
        engine.tick_count(),
        tick_before,
        "paused step must not advance"
    );
    assert_eq!(engine.ui_action(resume_id), 4);
    assert!(!engine.is_paused());
    engine.step();
    assert_eq!(engine.tick_count(), tick_before + 1);
    let _ = engine.ui_action(restart_id);
    assert_eq!(engine.player_health(), 3.0);
    assert_eq!(engine.active_scene_index(), 0);
}

#[test]
fn custom_ui_change_scene_and_win_actions_route_through_engine() {
    let mut project = template_project();
    let level2 = project.scenes[1].id;
    let screen_id = Id(project.next_id);
    let go_id = Id(project.next_id + 1);
    let win_id = Id(project.next_id + 2);
    let button = |id: Id, name: &str, action: UiAction| UiWidget {
        id,
        name: name.into(),
        kind: UiWidgetKind::Button,
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 50.0,
        anchor: UiAnchor::TopLeft,
        text: name.into(),
        text_en: Some(name.into()),
        binding: None,
        image: None,
        action,
        style: UiStyle::Primary,
        font_size: 16.0,
        visible: true,
        max_value: None,
    };
    project.ui_screens.push(UiScreen {
        id: screen_id,
        name: "Extra".into(),
        kind: UiScreenKind::Settings,
        widgets: vec![
            button(go_id, "go-level-2", UiAction::ChangeScene { scene: level2 }),
            button(win_id, "win-now", UiAction::Win),
        ],
    });
    project.next_id += 3;
    project.validate().unwrap();
    let (_compiled, mut engine) = RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
    assert_eq!(engine.ui_action(go_id), 1);
    assert_eq!(engine.active_scene_index(), 1);
    assert_eq!(engine.ui_action(win_id), 5);
    assert!(engine.goal_reached());
    assert_eq!(bindings(&engine)["goal"], true);
}

#[test]
fn ui_binding_variables_and_hearts_follow_simulation() {
    let mut project = template_project();
    let hero = project.scenes[0]
        .entities
        .iter()
        .find(|entity| entity.name == "Hero")
        .unwrap()
        .id;
    let coins_id = project.variables[0].id;
    project.behaviours.push(Behaviour {
        id: Id(project.next_id),
        name: "UI coins".into(),
        owner: Some(hero),
        cards: vec![
            BehaviourCard {
                trigger: BehaviourTrigger::OnStart,
                action: BehaviourAction::AddToVariable {
                    variable: coins_id,
                    amount: 2.0,
                },
            },
            BehaviourCard {
                trigger: BehaviourTrigger::OnStart,
                action: BehaviourAction::TakeDamage { amount: 1.0 },
            },
        ],
        script: None,
    });
    project.next_id += 1;
    project.validate().unwrap();
    let (_compiled, engine) = RuntimeEngine::compile_and_start(&project, &[], Some(3)).unwrap();
    let state = bindings(&engine);
    let hud = project
        .ui_screens
        .iter()
        .find(|screen| screen.kind == UiScreenKind::Hud)
        .unwrap();
    let hud_state = state["screens"]
        .as_array()
        .unwrap()
        .iter()
        .find(|screen| screen["id"] == hud.id.raw())
        .unwrap();
    let values = hud_state["widgets"].as_array().unwrap();
    let find = |name: &str| -> &serde_json::Value {
        let id = hud
            .widgets
            .iter()
            .find(|widget| widget.name == name)
            .unwrap()
            .id
            .raw();
        values.iter().find(|widget| widget["id"] == id).unwrap()
    };
    assert_eq!(find("coins")["text"], "2");
    assert_eq!(find("coins")["value"], 2.0);
    assert_eq!(find("hearts")["value"], 2.0);
    assert_eq!(find("hearts")["max"], 3.0);
}

#[test]
fn invalid_ui_screens_commands_and_undo_are_typed_and_reversible() {
    let project = template_project();
    let before = pixia_ir::serialize_project(&project).unwrap();
    let mut bus = CommandBus::new(project.clone()).unwrap();
    let mut changed = project.ui_screens[0].clone();
    changed.name = "HUD Updated".into();
    changed.widgets[0].text = "سلام".into();
    bus.execute_one(
        Actor::User,
        Command::SetUiScreen {
            screen: changed.clone(),
        },
    )
    .unwrap();
    let after = pixia_ir::serialize_project(bus.project()).unwrap();
    assert_ne!(after, before);
    assert_eq!(bus.project().ui_screens[0].name, "HUD Updated");
    bus.undo().unwrap();
    assert_eq!(pixia_ir::serialize_project(bus.project()).unwrap(), before);
    bus.redo().unwrap();
    assert_eq!(pixia_ir::serialize_project(bus.project()).unwrap(), after);

    let screen = UiScreen::new(Id(9001), "Menu 2", UiScreenKind::MainMenu);
    let bus_project = bus.project().clone();
    let mut bus2 = CommandBus::new(bus_project).unwrap();
    bus2.execute_one(
        Actor::User,
        Command::AddUiScreen {
            screen: screen.clone(),
        },
    )
    .unwrap();
    assert!(bus2
        .project()
        .ui_screens
        .iter()
        .any(|item| item.id == screen.id));
    let added = pixia_ir::serialize_project(bus2.project()).unwrap();
    bus2.undo().unwrap();
    assert!(!bus2
        .project()
        .ui_screens
        .iter()
        .any(|item| item.id == screen.id));
    bus2.redo().unwrap();
    assert_eq!(pixia_ir::serialize_project(bus2.project()).unwrap(), added);
    bus2.execute_one(
        Actor::User,
        Command::RemoveUiScreen {
            screen: screen.clone(),
            restore_next_id: None,
        },
    )
    .unwrap();
    assert!(!bus2
        .project()
        .ui_screens
        .iter()
        .any(|item| item.id == screen.id));

    let mut invalid = template_project();
    invalid.ui_screens[0].widgets[0].width = 0.0;
    assert!(matches!(
        invalid.validate(),
        Err(pixia_ir::ValidationError::InvalidUiScreen { .. })
    ));
    let mut invalid = template_project();
    invalid.ui_screens[0].widgets[0].binding = Some(UiBinding::Variable {
        variable: Id(99999),
    });
    assert!(matches!(
        invalid.validate(),
        Err(pixia_ir::ValidationError::InvalidUiScreen { .. })
    ));
    let mut invalid = template_project();
    invalid.ui_screens[0].widgets[0].action = UiAction::ChangeScene { scene: Id(99999) };
    assert!(matches!(
        invalid.validate(),
        Err(pixia_ir::ValidationError::InvalidUiScreen { .. })
    ));
    let mut invalid = template_project();
    invalid.ui_screens[1].name = invalid.ui_screens[0].name.clone();
    assert!(matches!(
        invalid.validate(),
        Err(pixia_ir::ValidationError::InvalidUiScreen { .. })
    ));

    let mut invalid = starter_project("Bar Type");
    let text_var = Id(600);
    invalid.variables.push(pixia_ir::Variable {
        id: text_var,
        name: "title".into(),
        scope: pixia_ir::VariableScope::Global,
        value: pixia_ir::VariableValue::Text("hi".into()),
        persistent: false,
    });
    let bar = UiWidget {
        id: Id(601),
        name: "bar".into(),
        kind: UiWidgetKind::Bar,
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 20.0,
        anchor: UiAnchor::TopLeft,
        text: String::new(),
        text_en: None,
        binding: Some(UiBinding::Variable { variable: text_var }),
        image: None,
        action: UiAction::None,
        style: UiStyle::Secondary,
        font_size: 16.0,
        visible: true,
        max_value: Some(10.0),
    };
    invalid.ui_screens.push(UiScreen {
        id: Id(602),
        name: "Hud".into(),
        kind: UiScreenKind::Hud,
        widgets: vec![bar.clone()],
    });
    invalid.next_id = 603;
    assert!(matches!(
        invalid.validate(),
        Err(pixia_ir::ValidationError::InvalidUiScreen { .. })
    ));

    let mut bus = CommandBus::new(starter_project("UI Reject")).unwrap();
    let before_bytes = pixia_ir::serialize_project(bus.project()).unwrap();
    let bad_screen = UiScreen {
        id: Id(700),
        name: "Bad".into(),
        kind: UiScreenKind::MainMenu,
        widgets: vec![UiWidget {
            id: Id(701),
            width: 0.0,
            ..bar
        }],
    };
    let err = bus
        .execute_one(Actor::User, Command::AddUiScreen { screen: bad_screen })
        .unwrap_err();
    assert!(matches!(err, pixia_commands::CommandError::Validation(_)));
    assert_eq!(
        pixia_ir::serialize_project(bus.project()).unwrap(),
        before_bytes
    );
}
