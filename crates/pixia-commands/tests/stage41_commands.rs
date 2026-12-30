//! Stage 41 command contract tests: mobile settings + touch controls through
//! the Command Bus with inverse/undo/validation/schema 18.
use pixia_commands::{starter_project, Actor, Command, CommandBus};
use pixia_ir::{
    deserialize_project, serialize_project, MobileOrientation, MobileSettings, TouchAction,
    TouchControl, TouchControlKind, MAX_TOUCH_CONTROLS,
};

#[test]
fn mobile_settings_and_touch_controls_undo_redo_validate_and_roundtrip() {
    let mut bus = CommandBus::new(starter_project("Mobile Commands")).unwrap();
    assert_eq!(
        bus.project().mobile.orientation,
        MobileOrientation::Landscape
    );
    assert_eq!(bus.project().touch_controls.len(), 4);

    let before = bus.project().clone();
    let settings = MobileSettings {
        orientation: MobileOrientation::Portrait,
        safe_area_inset: 32,
        default_low_tier: false,
    };
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetMobileSettings {
                settings: settings.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("mobile")));
    assert_eq!(bus.project().mobile, settings);
    // Same value again is a no-op, not an empty transaction.
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetMobileSettings {
                settings: settings.clone(),
            },
        )
        .is_err());
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before);
    bus.redo().unwrap();
    assert_eq!(bus.project().mobile.safe_area_inset, 32);

    let mut controls = bus.project().touch_controls.clone();
    controls.push(TouchControl {
        key: "pause".into(),
        kind: TouchControlKind::Button,
        action: TouchAction::Pause,
        x: 440.0,
        y: 20.0,
        width: 80.0,
        height: 80.0,
        label_fa: "مکث".into(),
        label_en: "Pause".into(),
    });
    controls[0].x = 48.0;
    let before_controls = bus.project().clone();
    let tx = bus
        .execute_one(
            Actor::User,
            Command::SetTouchControls {
                controls: controls.clone(),
            },
        )
        .unwrap();
    assert!(tx
        .events
        .iter()
        .any(|event| event.field.as_deref() == Some("touchControls")));
    assert_eq!(bus.project().touch_controls, controls);
    bus.undo().unwrap();
    assert_eq!(bus.project(), &before_controls);
    bus.redo().unwrap();
    assert_eq!(bus.project().touch_controls.len(), 5);

    let text = serialize_project(bus.project()).unwrap();
    assert!(text.contains("\"touchControls\""));
    let parsed = deserialize_project(&text).unwrap();
    assert_eq!(parsed.schema_version, 18);
    assert_eq!(parsed, *bus.project());

    // Invalid layout: duplicate key, joystick with wrong action, out of bounds,
    // huge label, too many controls, safe area out of range.
    let mut duplicate = controls.clone();
    duplicate[1].key = duplicate[0].key.clone();
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetTouchControls {
                controls: duplicate
            }
        )
        .is_err());
    let mut bad_stick = controls.clone();
    bad_stick[0].action = TouchAction::Fire;
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetTouchControls {
                controls: bad_stick
            }
        )
        .is_err());
    let mut bad_bounds = controls.clone();
    bad_bounds[0].x = 970.0;
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetTouchControls {
                controls: bad_bounds
            }
        )
        .is_err());
    let mut too_many = controls.clone();
    while too_many.len() <= MAX_TOUCH_CONTROLS {
        too_many.push(TouchControl {
            key: format!("extra-{}", too_many.len()),
            kind: TouchControlKind::Button,
            action: TouchAction::Jump,
            x: 100.0,
            y: 100.0,
            width: 64.0,
            height: 64.0,
            label_fa: "پرش".into(),
            label_en: "Jump".into(),
        });
    }
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetTouchControls { controls: too_many }
        )
        .is_err());
    assert!(bus
        .execute_one(
            Actor::User,
            Command::SetMobileSettings {
                settings: MobileSettings {
                    safe_area_inset: 65,
                    ..settings
                },
            },
        )
        .is_err());
    // Failed commands left project untouched.
    assert_eq!(bus.project().touch_controls, controls);
    assert_eq!(bus.project().schema_version, 18);
}
