//! Stage 15 camera playtests: deterministic follow, bounds, shake decay, zoom
//! zones, behaviour cards, weighted CameraTarget focus and pixel-perfect rules.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger,
    CameraSettings, CameraTarget, Component, Id, ZoomZone,
};
use pixia_physics::ACTION_RIGHT;
use pixia_runtime_wasm::RuntimeEngine;

fn template_project() -> pixia_ir::Project {
    deserialize_project(include_str!("../../../templates/platformer/project.json"))
        .expect("template project deserializes")
}

fn camera_frame(engine: &RuntimeEngine) -> (f32, f32, f32, f32, f32) {
    (
        engine.camera_x(),
        engine.camera_y(),
        engine.camera_zoom(),
        engine.camera_shake_x(),
        engine.camera_shake_y(),
    )
}

#[test]
fn template_camera_stays_in_bounds_follows_zooms_and_shake_decays() {
    let project = template_project();
    project.validate().unwrap();
    let (_compiled, mut engine) =
        RuntimeEngine::compile_and_start(&project, &[], Some(0x5049_5849)).unwrap();

    // OnStart camera shake is live at tick 1 and decays deterministically to 0.
    engine.set_input(0);
    engine.step();
    let early_shake = engine.camera_shake_x().abs() + engine.camera_shake_y().abs();
    assert!(early_shake > 0.0, "OnStart shake should move the camera");
    for _ in 0..40 {
        engine.step();
    }
    assert_eq!(engine.camera_shake_x(), 0.0);
    assert_eq!(engine.camera_shake_y(), 0.0);

    // Hold right: the camera never leaves the scene bounds, enters the level 1
    // zoom zone around x=760..1020 and returns toward base zoom afterwards.
    let scene_w = 1280.0_f32;
    let mut max_zoom = 1.0_f32;
    let mut reached_zoom_zone = false;
    let mut returned_after_zone = false;
    for _ in 0..520 {
        engine.set_input(ACTION_RIGHT);
        engine.step();
        let (cx, cy, zoom, _, _) = camera_frame(&engine);
        let view_w = 960.0 / zoom.max(0.01);
        let view_h = 540.0 / zoom.max(0.01);
        let max_x = (scene_w - view_w).max(0.0);
        let max_y = (540.0 - view_h).max(0.0);
        assert!(
            cx >= -0.001 && cx <= max_x + 0.001,
            "camera x {cx} out of bounds 0..={max_x}"
        );
        assert!(
            cy >= -0.001 && cy <= max_y + 0.001,
            "camera y {cy} out of bounds 0..={max_y}"
        );
        max_zoom = max_zoom.max(zoom);
        let hero_x = engine.state_floats()[1];
        if hero_x > 800.0 && hero_x < 960.0 && zoom > 1.05 {
            reached_zoom_zone = true;
        }
        if hero_x > 1050.0 && zoom < 1.02 {
            returned_after_zone = true;
            break;
        }
        if engine.active_scene_index() == 1 {
            break;
        }
    }
    assert!(
        reached_zoom_zone,
        "zoom zone should raise zoom while hero is inside (max {max_zoom})"
    );
    assert!(
        returned_after_zone,
        "zoom should return to base after leaving the zone (max {max_zoom})"
    );
    assert!(max_zoom > 1.05 && max_zoom <= 1.16);
}

#[test]
fn camera_cards_pan_zoom_follow_and_replay_deterministically() {
    let run = || {
        let mut bus = CommandBus::new(template_project()).unwrap();
        let scene = bus.project().scenes[0].id;
        let hero = bus.project().scenes[0]
            .entities
            .iter()
            .find(|entity| entity.name == "Hero")
            .unwrap()
            .id;
        let camera = CameraSettings {
            follow: true,
            stiffness: 8.0,
            lookahead: 60.0,
            bounds: false,
            zoom: 1.0,
            ..CameraSettings::default()
        };
        bus.execute_one(Actor::User, Command::SetSceneCamera { scene, camera })
            .unwrap();
        let behaviour = Behaviour {
            id: Id(bus.project().next_id),
            name: "Cutscene".to_string(),
            owner: Some(hero),
            cards: vec![
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::CameraPan {
                        x: 600.0,
                        y: 300.0,
                        duration: 0.5,
                    },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::CameraZoom {
                        zoom: 1.5,
                        duration: 0.25,
                    },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::CameraFollow {
                        target: "player".to_string(),
                    },
                },
            ],
            script: None,
        };
        bus.execute_one(Actor::User, Command::AttachBehaviour { behaviour })
            .unwrap();
        let project = bus.project().clone();
        project.validate().unwrap();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
        let mut trace = Vec::new();
        for _ in 0..90 {
            engine.set_input(0);
            engine.step();
            trace.push(camera_frame(&engine));
        }
        trace
    };

    let trace_a = run();
    // Short pan (30 ticks) completes at tick 30 before follow takes over on the
    // next tick; zoom tweens to 1.5 in 15 ticks (0.25s).
    let pan_done = trace_a[29];
    assert!(
        (pan_done.0 - (600.0 - 480.0)).abs() < 1.0,
        "pan x {:?}",
        pan_done
    );
    assert!(
        (pan_done.1 - (300.0 - 270.0)).abs() < 1.0,
        "pan y {:?}",
        pan_done
    );
    assert!((pan_done.2 - 1.5).abs() < 0.01, "zoom tween {:?}", pan_done);
    let tail = trace_a[89];
    assert!(
        tail.0 < pan_done.0 - 5.0,
        "follow should pull camera back to hero: {:?}",
        tail
    );
    let trace_b = run();
    assert_eq!(trace_a, trace_b, "camera replay must be tick-identical");
}

#[test]
fn camera_target_component_blends_focus_and_pixel_perfect_rounds() {
    let build = |with_target: bool, pixel_perfect: bool| {
        let mut bus = CommandBus::new(template_project()).unwrap();
        let scene = bus.project().scenes[0].id;
        let camera = CameraSettings {
            stiffness: 6.0,
            lookahead: 0.0,
            bounds: false,
            zoom: 1.0,
            pixel_perfect,
            ..CameraSettings::default()
        };
        bus.execute_one(Actor::User, Command::SetSceneCamera { scene, camera })
            .unwrap();
        if with_target {
            let goal = bus.project().scenes[0]
                .entities
                .iter()
                .find(|entity| entity.name == "Goal")
                .unwrap()
                .id;
            bus.execute_one(
                Actor::User,
                Command::AddComponent {
                    entity: goal,
                    component: Component::CameraTarget(CameraTarget {
                        weight: 3.0,
                        lookahead: 20.0,
                    }),
                },
            )
            .unwrap();
        }
        let project = bus.project().clone();
        project.validate().unwrap();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(11)).unwrap();
        for _ in 0..20 {
            engine.set_input(ACTION_RIGHT);
            engine.step();
            if engine.active_scene_index() == 1 {
                break;
            }
        }
        engine.camera_x()
    };
    let plain = build(false, true);
    let weighted = build(true, true);
    assert!(
        weighted > plain + 20.0,
        "CameraTarget should pull focus: {plain} vs {weighted}"
    );
    assert_eq!(plain, plain.round(), "pixel-perfect camera x is an integer");
    assert_eq!(
        weighted,
        weighted.round(),
        "pixel-perfect camera x is an integer"
    );
    let smooth = build(true, false);
    assert!(
        (smooth - smooth.round()).abs() > 0.0001,
        "non-pixel-perfect camera keeps sub-pixel position ({smooth})"
    );
}

#[test]
fn invalid_camera_settings_and_targets_are_typed_errors() {
    let mut project = starter_project("Bad Camera");
    project.scenes[0].camera.stiffness = 0.0;
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidCamera { .. })
    ));

    let mut project = starter_project("Bad Zone");
    project.scenes[0].camera.zoom_zones.push(ZoomZone {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 10.0,
        zoom: 1.2,
    });
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidCamera { .. })
    ));

    let mut project = template_project();
    let entity = &mut project.scenes[0].entities[0];
    entity
        .components
        .push(Component::CameraTarget(CameraTarget {
            weight: 99.0,
            lookahead: 80.0,
        }));
    assert!(matches!(
        project.validate(),
        Err(pixia_ir::ValidationError::InvalidComponent { .. })
    ));

    let mut project = starter_project("Bad Behaviour");
    let behaviour = Behaviour {
        id: Id(project.next_id),
        name: "Bad".to_string(),
        owner: None,
        cards: vec![BehaviourCard {
            trigger: BehaviourTrigger::OnStart,
            action: BehaviourAction::CameraShake {
                strength: 2.0,
                duration: 1.0,
            },
        }],
        script: None,
    };
    project.behaviours.push(behaviour);
    assert!(project.validate().is_err());

    // Command Bus rejects invalid camera settings without mutating the project.
    let mut bus = CommandBus::new(starter_project("Camera Reject")).unwrap();
    let before = pixia_ir::serialize_project(bus.project()).unwrap();
    let scene = bus.project().scenes[0].id;
    let err = bus
        .execute_one(
            Actor::User,
            Command::SetSceneCamera {
                scene,
                camera: CameraSettings {
                    zoom: 9.0,
                    ..CameraSettings::default()
                },
            },
        )
        .unwrap_err();
    assert!(matches!(err, pixia_commands::CommandError::Validation(_)));
    assert_eq!(pixia_ir::serialize_project(bus.project()).unwrap(), before);
}
