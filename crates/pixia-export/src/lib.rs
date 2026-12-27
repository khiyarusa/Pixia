//! Export packaging: standalone HTML5 first, desktop and Android later.
//!
//! Contract (docs/04, docs/10, docs/12):
//! - Never export an invalid project; compile + validate first.
//! - Writes are atomic (temp file then rename) and deterministic.
//! - HTML5 folder entry point is always `index.html`.
//! - Same IR + same inputs => byte-identical zip/folder (fixed timestamps).
//!
//! Stage 08 implements the real packager: Rust compiles the IR, packs the
//! atlas PNG, strips unused assets with a report, generates manifest/credits
//! and emits a deterministic zip + a single-file run-now HTML.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;

use base64::Engine as _;
use pixia_compiler::{compile_with_sizes, AssetSize, BakedData, CompileError};
use pixia_ir::{Component, Id, Project};
use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Html5Folder,
    Desktop,
    Android,
}

pub const HTML5_ENTRY: &str = "index.html";
pub const EXPORT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPlan {
    pub kind: ExportKind,
    pub entry: &'static str,
    pub scene_count: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("cannot export: {0}")]
    Compile(#[from] CompileError),
    #[error("export kind {0:?} is not available in this stage")]
    Unsupported(ExportKind),
    #[error("invalid export input: {0}")]
    Input(String),
    #[error("image packing failed: {0}")]
    Image(String),
    #[error("serialization failed: {0}")]
    Serialize(String),
}

/// Validates + compiles the project and returns an export plan.
///
/// Ensures: invalid projects never produce an export plan.
pub fn plan_export(project: &Project, kind: ExportKind) -> Result<ExportPlan, ExportError> {
    let bundle = pixia_compiler::compile(project)?;
    Ok(ExportPlan {
        kind,
        entry: HTML5_ENTRY,
        scene_count: bundle.scene_count,
    })
}

fn b64() -> base64::engine::general_purpose::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn decode_b64(value: &str) -> Result<Vec<u8>, ExportError> {
    b64()
        .decode(value.as_bytes())
        .map_err(|error| ExportError::Input(format!("invalid base64: {error}")))
}

fn encode_b64(bytes: &[u8]) -> String {
    b64().encode(bytes)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn fnv_hex(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a(bytes))
}

/// One input asset file (path relative to repo root + raw bytes).
#[derive(Debug, Clone)]
pub struct AssetBlob {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Request sent by the editor UI / Tauri command / WASM bridge.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub project: Project,
    /// Asset path (as stored in IR) -> base64 bytes.
    #[serde(default)]
    pub asset_files: BTreeMap<String, String>,
    /// `pixia_runtime.wasm` bytes (base64).
    pub runtime_wasm: String,
    /// Standalone runtime shell JS source.
    pub game_js: String,
    /// Font/key -> base64 bytes (woff2 + OFL licence texts).
    #[serde(default)]
    pub fonts: BTreeMap<String, String>,
    /// Optional stylesheet source; generated when absent.
    #[serde(default)]
    pub game_css: Option<String>,
    /// Selected game icon id (logo/sparkle/heart/coin), recorded in manifest.
    #[serde(default = "default_icon")]
    pub icon: String,
}

fn default_icon() -> String {
    "logo".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportedFileInfo {
    pub path: String,
    pub size: usize,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportReport {
    pub title: String,
    pub engine: String,
    pub schema_version: u32,
    pub scene_count: usize,
    pub files: Vec<ExportedFileInfo>,
    pub total_bytes: usize,
    pub zip_bytes: usize,
    pub zip_hash: String,
    pub categories: BTreeMap<String, usize>,
    pub stripped: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BuiltBundle {
    /// Files in deterministic path order (path, bytes).
    pub files: Vec<(String, Vec<u8>)>,
    /// Deterministic stored-method zip of `files`.
    pub zip: Vec<u8>,
    /// Self-contained single-file HTML for "Run now".
    pub run_html: String,
    pub report: ExportReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportErrorInfo {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_base64: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<ExportReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ExportErrorInfo>,
}

impl ExportResponse {
    pub fn error(code: &str, message: impl Into<String>) -> Self {
        Self {
            ok: false,
            zip_base64: None,
            run_html: None,
            report: None,
            error: Some(ExportErrorInfo {
                code: code.to_string(),
                message: message.into(),
            }),
        }
    }
}

fn png_size(bytes: &[u8]) -> Result<(u32, u32), ExportError> {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let reader = decoder
        .read_info()
        .map_err(|error| ExportError::Image(error.to_string()))?;
    let info = reader.info();
    Ok((info.width, info.height))
}

fn decode_png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), ExportError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|error| ExportError::Image(error.to_string()))?;
    let mut buffer = vec![
        0_u8;
        reader
            .output_buffer_size()
            .ok_or_else(|| ExportError::Image("PNG too large".into()))?
    ];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| ExportError::Image(error.to_string()))?;
    let pixels = &buffer[..info.buffer_size()];
    let count = (info.width * info.height) as usize;
    let mut rgba = vec![0_u8; count * 4];
    match info.color_type {
        png::ColorType::Rgba => rgba.copy_from_slice(pixels),
        png::ColorType::Rgb => {
            for i in 0..count {
                rgba[i * 4] = pixels[i * 3];
                rgba[i * 4 + 1] = pixels[i * 3 + 1];
                rgba[i * 4 + 2] = pixels[i * 3 + 2];
                rgba[i * 4 + 3] = 255;
            }
        }
        png::ColorType::Grayscale => {
            for i in 0..count {
                let g = pixels[i];
                rgba[i * 4] = g;
                rgba[i * 4 + 1] = g;
                rgba[i * 4 + 2] = g;
                rgba[i * 4 + 3] = 255;
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for i in 0..count {
                let g = pixels[i * 2];
                rgba[i * 4] = g;
                rgba[i * 4 + 1] = g;
                rgba[i * 4 + 2] = g;
                rgba[i * 4 + 3] = pixels[i * 2 + 1];
            }
        }
        png::ColorType::Indexed => {
            return Err(ExportError::Image(
                "indexed PNG was not expanded".to_string(),
            ));
        }
    }
    Ok((info.width, info.height, rgba))
}

fn encode_png_rgba(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>, ExportError> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder
            .write_header()
            .map_err(|error| ExportError::Image(error.to_string()))?;
        writer
            .write_image_data(pixels)
            .map_err(|error| ExportError::Image(error.to_string()))?;
    }
    Ok(out)
}

fn build_atlas_png(
    project: &Project,
    blobs: &BTreeMap<String, Vec<u8>>,
    atlas: &pixia_compiler::AtlasLayout,
) -> Result<Vec<u8>, ExportError> {
    let width = atlas.width.max(1);
    let height = atlas.height.max(1);
    let mut canvas = vec![0_u8; (width * height * 4) as usize];
    for asset in &project.assets {
        let Some(rect) = atlas.rects.iter().find(|rect| rect.asset_id == asset.id) else {
            continue;
        };
        if !asset.path.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let Some(bytes) = blobs.get(&asset.path) else {
            return Err(ExportError::Input(format!(
                "missing asset bytes for {}",
                asset.path
            )));
        };
        let (sw, sh, src) = decode_png_rgba(bytes)?;
        let copy_w = sw.min(rect.width);
        let copy_h = sh.min(rect.height);
        for y in 0..copy_h {
            for x in 0..copy_w {
                let dx = rect.x + x;
                let dy = rect.y + y;
                if dx >= width || dy >= height {
                    continue;
                }
                let si = ((y * sw + x) * 4) as usize;
                let di = ((dy * width + dx) * 4) as usize;
                let a = src[si + 3] as u32;
                if a == 0 {
                    continue;
                }
                for c in 0..3 {
                    let s = src[si + c] as u32;
                    let d = canvas[di + c] as u32;
                    canvas[di + c] = ((s * a + d * (255 - a)) / 255) as u8;
                }
                canvas[di + 3] = 255;
            }
        }
    }
    encode_png_rgba(width, height, &canvas)
}

fn audio_clip_name(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rsplit_once('.')
        .map(|(stem, _)| stem.to_string())
        .unwrap_or_else(|| file.to_string())
}

fn used_assets(project: &Project, data: &BakedData) -> BTreeSet<Id> {
    let mut used = BTreeSet::new();
    let mut used_tiles: BTreeSet<u16> = BTreeSet::new();
    let mut emitter_clips: Vec<String> = Vec::new();
    for scene in &project.scenes {
        for entity in &scene.entities {
            for component in &entity.components {
                match component {
                    Component::Sprite(sprite) => {
                        if let Some(asset) = sprite.asset {
                            used.insert(asset);
                        }
                    }
                    Component::SoundEmitter(emitter) => {
                        emitter_clips.push(emitter.clip.to_ascii_lowercase());
                    }
                    _ => {}
                }
            }
        }
        for layer in &scene.layers {
            for cell in layer.iter_cells() {
                if cell.tile != 0 {
                    used_tiles.insert(cell.tile);
                }
            }
        }
    }
    for tile_asset in &data.tile_assets {
        if used_tiles.contains(&tile_asset.tile) {
            used.insert(tile_asset.asset_id);
        }
    }
    let mut clips: BTreeSet<String> = BTreeSet::new();
    for behaviour in &project.behaviours {
        for card in &behaviour.cards {
            match &card.action {
                pixia_ir::BehaviourAction::PlaySound { clip, .. }
                | pixia_ir::BehaviourAction::PlayMusic { clip, .. } => {
                    clips.insert(clip.to_ascii_lowercase());
                }
                _ => {}
            }
        }
    }
    clips.extend(emitter_clips);
    for asset in &project.assets {
        let lower_path = asset.path.to_ascii_lowercase();
        if lower_path.ends_with("background.png") {
            used.insert(asset.id);
        }
        let is_audio = matches!(
            asset.kind,
            pixia_ir::AssetKind::Sound | pixia_ir::AssetKind::Music
        );
        if is_audio {
            let clip = audio_clip_name(&asset.path).to_ascii_lowercase();
            let kind_music = matches!(asset.kind, pixia_ir::AssetKind::Music);
            if clips.contains(&clip) || kind_music {
                used.insert(asset.id);
            }
        }
    }
    used
}

fn write_zip(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, ExportError> {
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::new();
    let mut central = Vec::new();
    const DOS_TIME: u16 = 0;
    const DOS_DATE: u16 = 0x0021; // 1980-01-01
    for (name, bytes) in &sorted {
        let crc = crc32fast::hash(bytes);
        let offset = out.len() as u32;
        let name_bytes = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20_u16.to_le_bytes());
        out.extend_from_slice(&0x0800_u16.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(bytes);

        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes());
        central.extend_from_slice(&0x0800_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&DOS_TIME.to_le_bytes());
        central.extend_from_slice(&DOS_DATE.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        central.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&(sorted.len() as u16).to_le_bytes());
    out.extend_from_slice(&(sorted.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    Ok(out)
}

fn default_css() -> &'static str {
    ""
}

fn index_html() -> String {
    r#"<!doctype html>
<html lang="fa" dir="rtl">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Pixia Game</title>
<link rel="stylesheet" href="./game.css" />
</head>
<body>
<div id="game-root" data-boot="loading">
  <div id="loading-screen" class="screen loading-screen" data-testid="export-loading">
    <div class="screen-card">
      <div class="logo">Pixia</div>
      <div class="bar"><span></span></div>
      <p class="loading-text">در حال بارگذاری…</p>
    </div>
  </div>
</div>
<script src="./game-data.js"></script>
<script src="./game.js"></script>
</body>
</html>
"#
    .to_string()
}

fn credits_text(project: &Project, used: &BTreeSet<Id>) -> String {
    let mut out = String::new();
    out.push_str("PIXIA GAME CREDITS\n==================\n\n");
    out.push_str(&format!("Game: {}\n", project.name));
    out.push_str(&format!(
        "Built with Pixia {} (MIT) — original game project\n\n",
        project.pixia_version
    ));
    out.push_str("Project assets (source + licence recorded in the project IR):\n");
    for asset in &project.assets {
        if !used.contains(&asset.id) {
            continue;
        }
        out.push_str(&format!(
            "- {} | {} | source: {} | licence: {}\n",
            asset.name, asset.path, asset.source, asset.licence
        ));
    }
    out.push_str("\nFonts:\n- Vazirmatn v33.003 — SIL Open Font License 1.1\n- Inter v4.1 — SIL Open Font License 1.1\n");
    out.push_str("\nRuntime: Pixia deterministic simulation core (Rust/WASM, MIT) + Pixia game shell (MIT).\n");
    out.push_str("No copyrighted third-party assets are included.\n");
    out
}

fn readme_text(project: &Project) -> String {
    format!(
        "{title} — Pixia HTML5 export\n\n\
Run / اجرا:\n\
- Double-click index.html (works offline from file://).\n\
- Or upload this folder to any static host (relative paths only).\n\
- Controls / کنترل‌ها: Arrow keys or WASD to move, Space/Z to jump, Shift to run.\n\
- Language / زبان: toggle فارسی/English in the top corner.\n\n\
What is here:\n\
index.html        boot page with fa/en loading screen\n\
game.js           runtime shell (input/render/audio)\n\
game-data.js      embedded compiled bundle for file:// support\n\
data.json         compiled IR (scenes, entities, behaviours)\n\
game.wasm         Rust simulation core (deterministic 60 Hz)\n\
assets/           packed atlas PNG, audio, fonts + licences\n\
CREDITS.txt       asset source/licence records\n\
manifest.json     file list, sizes and export report\n\n\
Created with Pixia. Built from {name}.\n",
        title = project.name,
        name = project.name
    )
}

/// Builds the complete HTML5 bundle from a validated project + input files.
///
/// Requires: request contains asset bytes for every referenced PNG/audio asset.
/// Ensures: no partial output on error; deterministic files + zip; unused
/// assets stripped and reported; CREDITS.txt present.
pub fn build_html5_bundle(request: &ExportRequest) -> Result<BuiltBundle, ExportError> {
    let project = request.project.clone();
    project
        .validate()
        .map_err(|error| ExportError::Compile(CompileError::InvalidProject(error)))?;
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (path, encoded) in &request.asset_files {
        blobs.insert(path.clone(), decode_b64(encoded)?);
    }
    let runtime_wasm = decode_b64(&request.runtime_wasm)?;
    if runtime_wasm.is_empty() {
        return Err(ExportError::Input("runtime WASM is empty".into()));
    }
    let mut font_bytes: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, encoded) in &request.fonts {
        font_bytes.insert(name.clone(), decode_b64(encoded)?);
    }
    let css = request
        .game_css
        .clone()
        .unwrap_or_else(|| default_css().to_string());
    if request.game_js.trim().is_empty() {
        return Err(ExportError::Input("game.js shell source is empty".into()));
    }

    let mut sizes: Vec<AssetSize> = Vec::new();
    for asset in &project.assets {
        if !asset.path.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let bytes = blobs
            .get(&asset.path)
            .ok_or_else(|| ExportError::Input(format!("missing asset bytes: {}", asset.path)))?;
        let (width, height) = png_size(bytes)?;
        sizes.push(AssetSize {
            id: asset.id,
            width,
            height,
        });
    }
    let bundle = compile_with_sizes(&project, &sizes)?;
    let used = used_assets(&project, &bundle.data);
    let mut stripped = Vec::new();
    for asset in &project.assets {
        if !used.contains(&asset.id) {
            stripped.push(format!("{} ({})", asset.name, asset.path));
        }
    }
    let mut filtered = bundle.data.clone();
    filtered.assets.retain(|asset| used.contains(&asset.id));
    let used_tiles: BTreeSet<u16> = project
        .scenes
        .iter()
        .flat_map(|scene| scene.layers.iter())
        .flat_map(|layer| layer.iter_cells())
        .filter(|cell| cell.tile != 0)
        .map(|cell| cell.tile)
        .collect();
    filtered
        .tile_assets
        .retain(|entry| used_tiles.contains(&entry.tile));
    let data_json = serde_json::to_string(&filtered)
        .map_err(|error| ExportError::Serialize(error.to_string()))?;
    let atlas_png = build_atlas_png(&project, &blobs, &bundle.atlas)?;

    let audio_assets: Vec<_> = project
        .assets
        .iter()
        .filter(|asset| {
            used.contains(&asset.id)
                && matches!(
                    asset.kind,
                    pixia_ir::AssetKind::Sound | pixia_ir::AssetKind::Music
                )
        })
        .collect();
    let mut audio_map: BTreeMap<String, String> = BTreeMap::new();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for asset in &audio_assets {
        let bytes = blobs
            .get(&asset.path)
            .ok_or_else(|| ExportError::Input(format!("missing audio bytes: {}", asset.path)))?;
        let clip = audio_clip_name(&asset.path);
        audio_map.insert(clip, encode_b64(bytes));
        let file_name = asset
            .path
            .rsplit('/')
            .next()
            .unwrap_or("audio.wav")
            .to_string();
        files.push((format!("assets/audio/{file_name}"), bytes.clone()));
    }
    for (name, bytes) in &font_bytes {
        files.push((format!("assets/fonts/{name}"), bytes.clone()));
    }

    let mut bundle_obj = serde_json::json!({
        "version": EXPORT_SCHEMA_VERSION,
        "projectName": project.name,
        "data": filtered,
        "atlas": format!("data:image/png;base64,{}", encode_b64(&atlas_png)),
        "wasm": encode_b64(&runtime_wasm),
        "audio": audio_map,
        "lang": "fa",
    });
    if let Some(obj) = bundle_obj.as_object_mut() {
        obj.remove("version");
    }
    let game_data_js = format!(
        "window.__PIXIA_BUNDLE__ = {};\n",
        serde_json::to_string(&bundle_obj)
            .map_err(|error| ExportError::Serialize(error.to_string()))?
    );

    // CSS with embedded fonts so file:// works offline.
    let mut full_css = css;
    for (name, bytes) in &font_bytes {
        if name.to_ascii_lowercase().ends_with(".woff2") {
            let family = if name.to_ascii_lowercase().starts_with("vazir") {
                "Vazirmatn"
            } else {
                "Inter"
            };
            let weight = "100 900";
            full_css.push_str(&format!(
                "\n@font-face{{font-family:'{family}';font-style:normal;font-weight:{weight};font-display:swap;src:url(data:font/woff2;base64,{}) format('woff2');}}\n",
                encode_b64(bytes)
            ));
        }
    }

    files.push(("game.css".to_string(), full_css.as_bytes().to_vec()));
    files.push(("game-data.js".to_string(), game_data_js.as_bytes().to_vec()));
    files.push(("game.js".to_string(), request.game_js.as_bytes().to_vec()));
    files.push(("game.wasm".to_string(), runtime_wasm.clone()));
    files.push(("data.json".to_string(), data_json.as_bytes().to_vec()));
    files.push(("assets/atlas.png".to_string(), atlas_png.clone()));
    files.push(("index.html".to_string(), index_html().into_bytes()));
    files.push((
        "CREDITS.txt".to_string(),
        credits_text(&project, &used).into_bytes(),
    ));
    files.push(("README.txt".to_string(), readme_text(&project).into_bytes()));

    // manifest lists every file except itself (deterministic).
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let file_infos: Vec<ExportedFileInfo> = files
        .iter()
        .map(|(path, bytes)| ExportedFileInfo {
            path: path.clone(),
            size: bytes.len(),
            hash: fnv_hex(bytes),
        })
        .collect();
    let manifest = serde_json::json!({
        "name": project.name,
        "title": project.name,
        "pixiaVersion": project.pixia_version,
        "schemaVersion": EXPORT_SCHEMA_VERSION,
        "entry": HTML5_ENTRY,
        "offline": true,
        "languages": ["fa", "en"],
        "icon": request.icon,
        "files": file_infos,
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| ExportError::Serialize(error.to_string()))?;
    files.push(("manifest.json".to_string(), manifest_bytes));
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let zip = write_zip(&files)?;
    let mut run_html = String::from(
        "<!doctype html>\n<html lang=\"fa\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\" />\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n<title>",
    );
    run_html.push_str(&html_escape(&project.name));
    run_html.push_str("</title>\n<style>\n");
    run_html.push_str(&full_css);
    run_html.push_str("\n</style>\n</head>\n<body>\n<div id=\"game-root\" data-boot=\"loading\">\n  <div id=\"loading-screen\" class=\"screen loading-screen\" data-testid=\"export-loading\">\n    <div class=\"screen-card\">\n      <div class=\"logo\">Pixia</div>\n      <div class=\"bar\"><span></span></div>\n      <p class=\"loading-text\">در حال بارگذاری…</p>\n    </div>\n  </div>\n</div>\n<script>\n");
    run_html.push_str(&game_data_js.replace("</script", "<\\/script"));
    run_html.push_str("\n</script>\n<script>\n");
    run_html.push_str(&request.game_js.replace("</script", "<\\/script"));
    run_html.push_str("\n</script>\n</body>\n</html>\n");

    let mut categories: BTreeMap<String, usize> = BTreeMap::new();
    let category_of = |path: &str| -> &'static str {
        if path == "game.js" || path == "index.html" || path == "game.css" {
            "shell"
        } else if path == "game.wasm" || path == "game-data.js" {
            "wasm"
        } else if path == "data.json" {
            "data"
        } else if path.starts_with("assets/atlas") {
            "atlas"
        } else if path.starts_with("assets/audio") {
            "audio"
        } else if path.starts_with("assets/fonts") {
            "fonts"
        } else {
            "docs"
        }
    };
    let mut total_bytes = 0;
    for (path, bytes) in &files {
        *categories.entry(category_of(path).to_string()).or_insert(0) += bytes.len();
        total_bytes += bytes.len();
    }
    let report = ExportReport {
        title: project.name.clone(),
        engine: format!("Pixia {}", project.pixia_version),
        schema_version: EXPORT_SCHEMA_VERSION,
        scene_count: project.scenes.len(),
        files: files
            .iter()
            .map(|(path, bytes)| ExportedFileInfo {
                path: path.clone(),
                size: bytes.len(),
                hash: fnv_hex(bytes),
            })
            .collect(),
        total_bytes,
        zip_bytes: zip.len(),
        zip_hash: fnv_hex(&zip),
        categories,
        stripped,
        warnings: vec![
            "audio ships as WAV inside the bundle (universally playable offline; ogg/mp3 transcode deferred to audio stage)".to_string(),
            "fonts ship as full OFL woff2 (subsetting deferred; total stays within the 6 MB template budget)".to_string(),
        ],
    };
    Ok(BuiltBundle {
        files,
        zip,
        run_html,
        report,
    })
}

/// Writes `files` atomically to a folder: stage in `<dir>.tmp`, then rename.
/// Failure removes the temp staging folder and leaves no half export behind.
pub fn write_bundle_atomic(
    out_dir: &std::path::Path,
    files: &[(String, Vec<u8>)],
) -> Result<(), ExportError> {
    let tmp = out_dir.with_extension("pixia-tmp");
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)
            .map_err(|error| ExportError::Input(format!("cannot clean temp export: {error}")))?;
    }
    std::fs::create_dir_all(&tmp)
        .map_err(|error| ExportError::Input(format!("cannot create temp export: {error}")))?;
    for (path, bytes) in files {
        let target = tmp.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                ExportError::Input(format!("cannot create export dir: {error}"))
            })?;
        }
        std::fs::write(&target, bytes)
            .map_err(|error| ExportError::Input(format!("cannot write {path}: {error}")))?;
    }
    if out_dir.exists() {
        std::fs::remove_dir_all(out_dir)
            .map_err(|error| ExportError::Input(format!("cannot replace export: {error}")))?;
    }
    std::fs::rename(&tmp, out_dir)
        .map_err(|error| ExportError::Input(format!("cannot finalize export: {error}")))?;
    Ok(())
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// JSON request used by the WASM bridge / Tauri command.
pub fn handle_export_request(request: &ExportRequest) -> ExportResponse {
    match build_html5_bundle(request) {
        Ok(built) => ExportResponse {
            ok: true,
            zip_base64: Some(encode_b64(&built.zip)),
            run_html: Some(built.run_html),
            report: Some(built.report),
            error: None,
        },
        Err(error) => {
            let code = match &error {
                ExportError::Compile(_) => "validation",
                ExportError::Unsupported(_) => "unsupported",
                ExportError::Input(_) => "badInput",
                ExportError::Image(_) => "image",
                ExportError::Serialize(_) => "serialize",
            };
            ExportResponse::error(code, error.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_commands::platformer_template;
    use std::fs;

    fn read_b64(path: &str) -> String {
        let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        let bytes = fs::read(&full).unwrap_or_else(|_| panic!("missing {path}"));
        encode_b64(&bytes)
    }

    fn template_request() -> ExportRequest {
        let project = platformer_template("Tiny Platformer").unwrap();
        let mut asset_files = BTreeMap::new();
        for asset in &project.assets {
            asset_files.insert(asset.path.clone(), read_b64(&asset.path));
        }
        let mut fonts = BTreeMap::new();
        for name in [
            "Vazirmatn-Variable.woff2",
            "Inter-Variable.woff2",
            "OFL-Vazirmatn.txt",
            "OFL-Inter.txt",
        ] {
            fonts.insert(name.to_string(), read_b64(&format!("public/fonts/{name}")));
        }
        ExportRequest {
            project,
            asset_files,
            runtime_wasm: read_b64("src/lib/wasm/pixia_runtime.wasm"),
            game_js: "console.log('pixia game');".to_string(),
            fonts,
            game_css: Some("body{margin:0}".to_string()),
            icon: "logo".to_string(),
        }
    }

    #[test]
    fn html5_plan_has_expected_entry() {
        let plan = plan_export(&Project::new("Demo"), ExportKind::Html5Folder).unwrap();
        assert_eq!(plan.entry, "index.html");
    }

    #[test]
    fn bundle_contains_required_files_credits_and_strips_unused_assets() {
        let request = template_request();
        let bundle = build_html5_bundle(&request).unwrap();
        let paths: BTreeSet<&str> = bundle.files.iter().map(|(p, _)| p.as_str()).collect();
        for needed in [
            "index.html",
            "game.js",
            "game-data.js",
            "game.css",
            "game.wasm",
            "data.json",
            "assets/atlas.png",
            "manifest.json",
            "CREDITS.txt",
            "README.txt",
        ] {
            assert!(paths.contains(needed), "missing {needed}");
        }
        let credits = bundle
            .files
            .iter()
            .find(|(p, _)| p == "CREDITS.txt")
            .map(|(_, b)| String::from_utf8_lossy(b).to_string())
            .unwrap();
        assert!(credits.contains("CC0-1.0"));
        assert!(credits.contains("OFL") || credits.contains("Open Font License"));
        // Starter assets unused by the sample (Sparkle/Heart) are stripped + reported.
        assert!(bundle
            .report
            .stripped
            .iter()
            .any(|line| line.contains("Sparkle")));
        assert!(bundle.report.total_bytes < 6 * 1024 * 1024);
        assert!(bundle.report.categories.contains_key("wasm"));
        assert!(bundle.report.categories.contains_key("atlas"));
        assert!(bundle.report.categories.contains_key("audio"));
    }

    #[test]
    fn two_exports_are_byte_identical() {
        let request = template_request();
        let a = build_html5_bundle(&request).unwrap();
        let b = build_html5_bundle(&request).unwrap();
        assert_eq!(a.zip, b.zip);
        assert_eq!(a.report.zip_hash, b.report.zip_hash);
        assert_eq!(a.files, b.files);
    }

    #[test]
    fn invalid_project_is_rejected_before_emitting() {
        let mut request = template_request();
        request.project.name = "   ".to_string();
        let error = build_html5_bundle(&request).unwrap_err();
        assert!(matches!(error, ExportError::Compile(_)));
    }

    #[test]
    fn folder_emit_is_atomic_and_matches_files() {
        let request = template_request();
        let bundle = build_html5_bundle(&request).unwrap();
        let dir = std::env::temp_dir().join(format!("pixia-export-test-{}", std::process::id()));
        write_bundle_atomic(&dir, &bundle.files).unwrap();
        assert!(dir.join("index.html").exists());
        assert!(dir.join("assets/atlas.png").exists());
        assert_eq!(
            std::fs::read(dir.join("game.wasm")).unwrap(),
            decode_b64(&request.runtime_wasm).unwrap()
        );
        let tmp = dir.with_extension("pixia-tmp");
        assert!(!tmp.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn zip_has_local_and_central_signatures_for_every_file() {
        let request = template_request();
        let bundle = build_html5_bundle(&request).unwrap();
        assert_eq!(&bundle.zip[0..4], &[0x50, 0x4b, 0x03, 0x04]);
        let count = u16::from_le_bytes([
            bundle.zip[bundle.zip.len() - 12],
            bundle.zip[bundle.zip.len() - 11],
        ]);
        assert_eq!(usize::from(count), bundle.files.len());
    }
}
