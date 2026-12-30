//! Stage 47 data-first mods: template zip, manifest/licence/version validation
//! and rejection of code-bearing or unsafe-path mods.
use pixia_commands::platformer_template;
use pixia_export::{build_mod_bundle, validate_mod_json};

#[test]
fn good_mod_template_validates_and_bad_mods_are_rejected() {
    let project = platformer_template("Tiny Platformer").unwrap();
    let (files, zip) = build_mod_bundle(&project).unwrap();
    assert!(zip.len() > 100);
    assert!(files.iter().any(|(p, _)| p == "mod.json"));
    let json = String::from_utf8(
        files
            .iter()
            .find(|(p, _)| p == "mod.json")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    let info = validate_mod_json(&json).expect("good mod validates");
    assert_eq!(info.id, "tiny-platformer");
    assert_eq!(info.licence, "CC0-1.0");
    assert_eq!(info.min_game_version, "1.0.0");
    assert_eq!(info.game_api_version, 1);

    // Missing licence is rejected (unlicensed content blocked).
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    value["licence"] = serde_json::json!("");
    assert!(validate_mod_json(&value.to_string()).is_err());
    // Wrong game version compatibility.
    let mut old = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    old["minGameVersion"] = serde_json::json!("2.0.0");
    assert!(validate_mod_json(&old.to_string())
        .unwrap_err()
        .contains("game version"));
    // Executable code is blocked in v1 (nested script key).
    let mut code = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    code["data"]["behaviours"][0]["script"] = serde_json::json!({"source": "alert(1)"});
    assert!(validate_mod_json(&code.to_string())
        .unwrap_err()
        .contains("executable code"));
    // Path traversal is rejected.
    let mut path = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    path["data"]["assets"][0]["path"] = serde_json::json!("../../etc/passwd");
    assert!(validate_mod_json(&path.to_string())
        .unwrap_err()
        .contains("unsafe asset path"));
    // Format version and malformed JSON are rejected without panic.
    assert!(validate_mod_json("{}").is_err());
    assert!(validate_mod_json("not json").is_err());
    assert!(validate_mod_json(&"x".repeat(600 * 1024)).is_err());
    // Arbitrary garbage never panics.
    for raw in ["", "[1,2,3]", "null", "{\"formatVersion\":1}"] {
        assert!(validate_mod_json(raw).is_err());
    }
}
