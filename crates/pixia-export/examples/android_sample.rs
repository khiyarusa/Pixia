//! Builds the sample platformer as an Android wrapper bundle for CI validation.
//!
//! Usage: cargo run -p pixia-export --example android_sample -- <out-dir>
//! Writes <out-dir>/sample-android.zip + extracted folder + html5-core folder.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use pixia_export::{build_android_bundle, build_html5_bundle, write_bundle_atomic, ExportRequest};

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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
    let game_css = fs::read_to_string(root.join("src/lib/export-game.css")).expect("game css");
    ExportRequest {
        project,
        asset_files,
        runtime_wasm: b64(&runtime),
        game_js,
        fonts,
        game_css: Some(game_css),
        icon: "logo".into(),
        target: "android".into(),
        desktop: None,
    }
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("pixia-android-sample"));
    let root = repo_root();
    let request = template_request(&root);
    let built = build_android_bundle(&request).expect("android bundle");
    fs::create_dir_all(&out).expect("out dir");
    fs::write(out.join("sample-android.zip"), &built.bundle.zip).expect("write zip");
    let android_dir = out.join("android-bundle");
    let html_dir = out.join("html5-core");
    let _ = fs::remove_dir_all(&android_dir);
    let _ = fs::remove_dir_all(&html_dir);
    write_bundle_atomic(&android_dir, &built.bundle.files).expect("write android");
    let html = build_html5_bundle(&request).expect("html5 bundle");
    write_bundle_atomic(&html_dir, &html.files).expect("write html5");
    println!(
        "android sample: {} files, {} bytes, unsigned={}, apkBuilt={}, coreFilesMatch={}, orientation={}, touchControls={}",
        built.info.wrapper_files,
        built.bundle.report.total_bytes,
        built.info.unsigned,
        built.info.apk_built,
        built.info.core_files_match,
        built.info.orientation,
        built.info.touch_controls
    );
}
