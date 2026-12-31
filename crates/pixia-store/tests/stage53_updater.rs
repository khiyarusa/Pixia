use pixia_store::updater::{
    scrub_crash_report, update_available, verify_update_payload, CrashReport, UpdateManifest,
};

#[test]
fn update_checksum_and_version_gate() {
    let payload = b"pixia-update-bytes";
    let digest = {
        use sha2::{Digest, Sha256};
        Sha256::digest(payload)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let manifest = UpdateManifest {
        version: "1.1.0".into(),
        notes_fa: "نسخهٔ تازه".into(),
        notes_en: "New release".into(),
        url: "https://example.com/pixia-1.1.0.bin".into(),
        sha256: digest.clone(),
        size: payload.len() as u64,
        signed: false,
    };
    assert!(verify_update_payload(&manifest, payload).is_ok());
    assert_eq!(update_available("1.0.0", "1.1.0"), Ok(true));
    assert_eq!(update_available("1.0.0", "1.0.0"), Ok(false));
    assert!(update_available("bad", "1.1.0").is_err());
    // Bad checksum, size, URL, missing changelog all rejected.
    let mut bad = manifest.clone();
    bad.sha256 = "00".repeat(32);
    assert!(verify_update_payload(&bad, payload)
        .unwrap_err()
        .contains("checksum"));
    let mut bad = manifest.clone();
    bad.size = 1;
    assert!(verify_update_payload(&bad, payload).is_err());
    let mut bad = manifest.clone();
    bad.url = "http://insecure.example/x".into();
    assert!(verify_update_payload(&bad, payload).is_err());
    let mut bad = manifest.clone();
    bad.notes_en = String::new();
    assert!(verify_update_payload(&bad, payload).is_err());
}

#[test]
fn crash_report_scrubs_paths_project_content_and_keys() {
    let report = CrashReport {
        app_version: "1.0.0".into(),
        platform: "linux".into(),
        message: "Failed to open /home/amin/secret-project/MyGame.pixia with sk-abcdefghijklmnop"
            .into(),
        stack: "at load (/home/amin/secret-project/src/main.ts:3) MySecretGame".into(),
        logs: vec![
            "project MySecretGame opened".into(),
            "token ghp_abcdefghijklmnopqrstuvwxyz".into(),
        ],
    };
    let safe = scrub_crash_report(
        &report,
        &["MySecretGame".to_string(), "secret-project".to_string()],
    );
    let text = format!("{:?}", safe);
    assert!(!text.contains("MySecretGame") && !text.contains("secret-project"));
    assert!(!text.contains("/home/amin") && !text.contains("sk-abc") && !text.contains("ghp_abc"));
    assert!(text.contains("[path]") && text.contains("[project]") && text.contains("[redacted]"));
    assert_eq!(safe.app_version, "1.0.0");
}
