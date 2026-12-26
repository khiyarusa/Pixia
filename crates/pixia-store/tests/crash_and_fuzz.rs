//! Crash-recovery kill -9 loop + malformed-archive fuzzing for pixia-store.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use pixia_store::{
    build_project_files, load_project_json, read_zip, recover_folder, save_folder_incremental,
};
use proptest::prelude::*;

const V0_FIXTURE: &str = include_str!("../tests/fixtures/project.v0.json");

fn project_named(name: &str) -> pixia_ir::Project {
    let mut project = load_project_json(V0_FIXTURE).unwrap().project;
    project.name = name.to_string();
    project
}

#[test]
fn autosave_child_helper() {
    let Ok(dir) = std::env::var("PIXIA_AUTOSAVE_CHILD") else {
        return;
    };
    let root = PathBuf::from(dir);
    let a =
        build_project_files(&project_named("Autosave A"), None, &BTreeMap::new(), None).unwrap();
    let b =
        build_project_files(&project_named("Autosave B"), None, &BTreeMap::new(), None).unwrap();
    let mut turn = 0u64;
    loop {
        let files = if turn % 2 == 0 { &a } else { &b };
        save_folder_incremental(&root, files).unwrap();
        turn = turn.wrapping_add(1);
    }
}

#[cfg(unix)]
#[test]
fn kill_9_during_autosave_loop_fifty_times_always_opens() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let root = std::env::temp_dir().join(format!("pixia-kill9-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for iteration in 0..50 {
        let mut child = Command::new(&exe)
            .arg("--exact")
            .arg("autosave_child_helper")
            .arg("--nocapture")
            .env("PIXIA_AUTOSAVE_CHILD", &root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn autosave child");
        let deadline = Instant::now() + Duration::from_secs(5);
        while !root.join("project.pixia.json").exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(Duration::from_millis(2 + (iteration % 7)));
        let _ = child.kill();
        let _ = child.wait();
        let recovered = recover_folder(&root).unwrap_or_else(|error| {
            panic!("iteration {iteration}: project did not open after kill -9: {error}")
        });
        recovered.project.validate().unwrap();
        assert!(
            recovered.project.name == "Autosave A" || recovered.project.name == "Autosave B",
            "unexpected project name {}",
            recovered.project.name
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn malformed_zips_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..2048)) {
        let _ = read_zip(&bytes);
    }

    #[test]
    fn arbitrary_project_text_never_panics(text in ".{0,400}") {
        let _ = load_project_json(&text);
    }

    #[test]
    fn valid_zips_with_random_names_are_sanitized(
        names in prop::collection::vec("[a-zA-Z0-9_./-]{1,40}", 1..8)
    ) {
        let mut entries = BTreeMap::new();
        for (index, name) in names.into_iter().enumerate() {
            entries.insert(name, vec![index as u8]);
        }
        // Use public zip export/import path for sanitisation; malformed names
        // must return a typed error rather than panicking.
        let project = project_named("Zip Fuzz");
        let mut assets = BTreeMap::new();
        for (name, bytes) in entries {
            assets.insert(name, bytes);
        }
        let result = pixia_store::export_project_zip(&project, None, &assets);
        if let Ok(exported) = result {
            let imported = pixia_store::import_project_zip(&exported.zip).unwrap();
            imported.project.validate().unwrap();
        }
    }
}
