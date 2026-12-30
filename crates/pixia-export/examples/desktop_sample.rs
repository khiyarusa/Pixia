//! Builds the sample platformer as a desktop wrapper bundle for CI matrices.
//!
//! Usage: cargo run -p pixia-export --example desktop_sample -- <out-dir>
//! Writes <out-dir>/sample-desktop.zip + extracted folder + html5-core.zip.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use pixia_export::{
    build_desktop_bundle, build_html5_bundle, write_bundle_atomic, DesktopSettings, ExportRequest,
};

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("pixia-desktop-sample"));
    let root = repo_root();
    let project = pixia_commands::platformer_template("Tiny Platformer").expect("template");
    let mut asset_files = BTreeMap::new();
    for asset in &project.assets {
        let bytes = fs::read(root.join(&asset.path)).expect("asset bytes");
        asset_files.insert(asset.path.clone(), b64(&bytes));
    }
    let mut fonts = BTreeMap::new();
    for name in [
        "Vazirmatn-Variable.woff2",
        "Inter-Variable.woff2",
        "OFL-Vazirmatn.txt",
        "OFL-Inter.txt",
    ] {
        let bytes = fs::read(root.join("public/fonts").join(name)).expect("font bytes");
        fonts.insert(name.to_string(), b64(&bytes));
    }
    let runtime = fs::read(root.join("src/lib/wasm/pixia_runtime.wasm")).expect("runtime wasm");
    let game_js = fs::read_to_string(root.join("src/lib/export-game.js")).expect("game js");
    let response = pixia_export::handle_export_request(&ExportRequest {
        project,
        asset_files,
        runtime_wasm: b64(&runtime),
        game_js,
        fonts,
        game_css: Some("body{margin:0}".into()),
        icon: "logo".into(),
        target: "desktop".into(),
        desktop: Some(DesktopSettings {
            width: 960,
            height: 540,
            fullscreen: false,
        }),
    });
    assert!(response.ok, "desktop export failed: {:?}", response.error);
    let info = response.desktop_info.expect("desktop info");
    let report = response.report.expect("report");
    assert!(info.core_files_match, "core files must match HTML5 export");
    fs::create_dir_all(&out).expect("out dir");
    let zip = base64::engine::general_purpose::STANDARD
        .decode(response.zip_base64.unwrap())
        .expect("zip base64");
    fs::write(out.join("sample-desktop.zip"), &zip).expect("write zip");

    // Re-run as HTML5 and write both folders for byte-identity verification.
    let html = build_html5_bundle(&template_request(&root)).expect("html5 bundle");
    let desktop = build_desktop_bundle(&template_request(&root), &DesktopSettings::default())
        .expect("desktop bundle");
    let html_dir = out.join("html5-core");
    let desktop_dir = out.join("desktop-bundle");
    let _ = fs::remove_dir_all(&html_dir);
    let _ = fs::remove_dir_all(&desktop_dir);
    write_bundle_atomic(&html_dir, &html.files).expect("write html5");
    write_bundle_atomic(&desktop_dir, &desktop.bundle.files).expect("write desktop");
    fs::write(out.join("sample-html5.zip"), &html.zip).expect("write html5 zip");
    println!(
        "desktop sample: {} files, {} bytes, unsigned={}, coreFilesMatch={}, coreHash={}",
        report.files.len(),
        report.total_bytes,
        info.unsigned,
        info.core_files_match,
        info.core_hash
    );
}

fn template_request(root: &Path) -> ExportRequest {
    let project = pixia_commands::platformer_template("Tiny Platformer").expect("template");
    let mut asset_files = BTreeMap::new();
    for asset in &project.assets {
        let bytes = fs::read(root.join(&asset.path)).expect("asset bytes");
        asset_files.insert(asset.path.clone(), b64(&bytes));
    }
    let mut fonts = BTreeMap::new();
    for name in [
        "Vazirmatn-Variable.woff2",
        "Inter-Variable.woff2",
        "OFL-Vazirmatn.txt",
        "OFL-Inter.txt",
    ] {
        let bytes = fs::read(root.join("public/fonts").join(name)).expect("font bytes");
        fonts.insert(name.to_string(), b64(&bytes));
    }
    let runtime = fs::read(root.join("src/lib/wasm/pixia_runtime.wasm")).expect("runtime wasm");
    let game_js = fs::read_to_string(root.join("src/lib/export-game.js")).expect("game js");
    ExportRequest {
        project,
        asset_files,
        runtime_wasm: b64(&runtime),
        game_js,
        fonts,
        game_css: Some("body{margin:0}".into()),
        icon: "logo".into(),
        target: String::new(),
        desktop: None,
    }
}
