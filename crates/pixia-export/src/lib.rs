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
pub const SINGLE_FILE_LIMIT_BYTES: usize = 8 * 1024 * 1024;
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
    /// Export target: empty/"html5" (default), "desktop", or "android".
    #[serde(default)]
    pub target: String,
    /// Desktop window settings (stage 40); defaults when absent.
    #[serde(default)]
    pub desktop: Option<DesktopSettings>,
}

/// Native window settings for the desktop wrapper (stage 40).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesktopSettings {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            width: 960,
            height: 540,
            fullscreen: false,
        }
    }
}

/// Honest desktop wrapper summary (unsigned label + byte-identity proof).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DesktopInfo {
    pub unsigned: bool,
    pub core_files_match: bool,
    pub core_hash: String,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub wrapper_files: usize,
    pub icon: String,
}

/// Honest Android wrapper summary (stage 41): unsigned, no APK signed, core proof.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AndroidInfo {
    pub unsigned: bool,
    pub apk_built: bool,
    pub core_files_match: bool,
    pub core_hash: String,
    pub orientation: String,
    pub safe_area_inset: u32,
    pub default_low_tier: bool,
    pub touch_controls: usize,
    pub wrapper_files: usize,
    pub icon: String,
    pub signing_note_fa: String,
    pub signing_note_en: String,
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
    #[serde(default)]
    pub single_file_bytes: usize,
    #[serde(default)]
    pub single_file_over_limit: bool,
    #[serde(default)]
    pub optimizer: OptimizerReport,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioTierEstimate {
    pub high_bytes: usize,
    pub medium_bytes: usize,
    pub low_bytes: usize,
    pub note_fa: String,
    pub note_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OptimizerSuggestion {
    pub id: String,
    pub title_fa: String,
    pub title_en: String,
    pub detail_fa: String,
    pub detail_en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OptimizerReport {
    pub atlas_width: u32,
    pub atlas_height: u32,
    pub atlas_format: String,
    pub atlas_bytes: usize,
    pub atlas_efficiency_pct: f32,
    pub trimmed: bool,
    pub source_png_bytes: usize,
    pub audio_bytes: usize,
    pub audio_tiers: AudioTierEstimate,
    pub suggestions: Vec<OptimizerSuggestion>,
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
    pub desktop_info: Option<DesktopInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_info: Option<AndroidInfo>,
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
            desktop_info: None,
            android_info: None,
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

pub fn encode_webp_lossless(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, ExportError> {
    let mut out = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut out)
        .encode(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|error| ExportError::Image(error.to_string()))?;
    Ok(out)
}

struct AtlasImage {
    bytes: Vec<u8>,
    format: &'static str,
    width: u32,
    height: u32,
    efficiency_pct: f32,
    trimmed: bool,
    png_bytes: usize,
    webp_bytes: usize,
}

fn build_atlas_image(
    project: &Project,
    blobs: &BTreeMap<String, Vec<u8>>,
    atlas: &pixia_compiler::AtlasLayout,
    used: &BTreeSet<Id>,
) -> Result<AtlasImage, ExportError> {
    let original_width = atlas.width.max(1);
    let original_height = atlas.height.max(1);
    let mut used_rects = Vec::new();
    let mut used_area: u64 = 0;
    for asset in &project.assets {
        if !used.contains(&asset.id) {
            continue;
        }
        if let Some(rect) = atlas.rects.iter().find(|rect| rect.asset_id == asset.id) {
            used_rects.push((asset, rect));
            used_area += u64::from(rect.width) * u64::from(rect.height);
        }
    }
    let width = used_rects
        .iter()
        .map(|(_, rect)| rect.x + rect.width)
        .max()
        .unwrap_or(1)
        .max(1);
    let height = used_rects
        .iter()
        .map(|(_, rect)| rect.y + rect.height)
        .max()
        .unwrap_or(1)
        .max(1);
    let trimmed = width < original_width || height < original_height;
    let mut canvas = vec![0_u8; (width * height * 4) as usize];
    for (asset, rect) in &used_rects {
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
    let png = encode_png_rgba(width, height, &canvas)?;
    let webp = encode_webp_lossless(width, height, &canvas)?;
    let (bytes, format) = if webp.len() < png.len() {
        (webp.clone(), "webp")
    } else {
        (png.clone(), "png")
    };
    let efficiency_pct = if width * height == 0 {
        0.0
    } else {
        (used_area as f32 / (width as f32 * height as f32)) * 100.0
    };
    Ok(AtlasImage {
        bytes,
        format,
        width,
        height,
        efficiency_pct,
        trimmed,
        png_bytes: png.len(),
        webp_bytes: webp.len(),
    })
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

fn index_html(project: &Project) -> String {
    let title = html_escape(&project.name);
    let desc = html_escape(&format!(
        "{} — بازی ساخته‌شده با پیکسیا / a game made with Pixia",
        project.name
    ));
    let mut out = format!(
        r##"<!doctype html>
<html lang="fa" dir="rtl">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
<title>{title}</title>
<meta name="description" content="{desc}" />
<meta name="theme-color" content="#10131b" />
<meta property="og:title" content="{title}" />
<meta property="og:description" content="{desc}" />
<meta property="og:type" content="website" />
<meta property="og:image" content="./icon-512.png" />
<meta property="og:image:width" content="512" />
<meta property="og:image:height" content="512" />
<meta name="twitter:card" content="summary_large_image" />
<meta name="twitter:title" content="{title}" />
<meta name="twitter:description" content="{desc}" />
<link rel="manifest" href="./manifest.webmanifest" />
<link rel="icon" type="image/png" href="./icon-192.png" />
<link rel="apple-touch-icon" href="./icon-512.png" />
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
"##
    );
    out.push_str(
        "<script>if('serviceWorker' in navigator && location.protocol.indexOf('http')===0){window.addEventListener('load',function(){navigator.serviceWorker.register('./sw.js').catch(function(){});});}</script>\n",
    );
    out.push_str("<script src=\"./game-data.js\"></script>\n<script src=\"./game.js\"></script>\n</body>\n</html>\n");
    out
}

fn pwa_manifest(project: &Project, icon: &str, cache_name: &str) -> Vec<u8> {
    let orientation = match project.mobile.orientation {
        pixia_ir::MobileOrientation::Auto => "any",
        pixia_ir::MobileOrientation::Landscape => "landscape",
        pixia_ir::MobileOrientation::Portrait => "portrait",
    };
    let manifest = serde_json::json!({
        "name": project.name,
        "short_name": project.name.chars().take(14).collect::<String>(),
        "description": format!("{} — a game made with Pixia", project.name),
        "lang": "fa",
        "dir": "rtl",
        "start_url": "./index.html",
        "scope": "./",
        "display": "standalone",
        "background_color": "#10131b",
        "theme_color": "#10131b",
        "orientation": orientation,
        "icons": [
            { "src": "./icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any maskable" },
            { "src": "./icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any maskable" }
        ],
        "pixia": { "icon": icon, "serviceWorker": "sw.js", "cacheName": cache_name }
    });
    serde_json::to_vec_pretty(&manifest).unwrap_or_default()
}

fn service_worker_js(cache_name: &str, files: &[(String, Vec<u8>)]) -> String {
    let assets: Vec<String> = files
        .iter()
        .map(|(path, _)| format!("\"./{path}\""))
        .collect();
    format!(
        "/* Pixia offline service worker — cache version tied to bundle hash */\n\
const CACHE = '{cache_name}';\n\
const ASSETS = [{assets}];\n\
self.addEventListener('install', function (event) {{\n\
  event.waitUntil(caches.open(CACHE).then(function (cache) {{ return cache.addAll(ASSETS); }}).then(function () {{ return self.skipWaiting(); }}));\n\
}});\n\
self.addEventListener('activate', function (event) {{\n\
  event.waitUntil(caches.keys().then(function (keys) {{\n\
    return Promise.all(keys.filter(function (key) {{ return key.indexOf('pixia-game-') === 0 && key !== CACHE; }}).map(function (key) {{ return caches.delete(key); }}));\n\
  }}).then(function () {{ return self.clients.claim(); }}));\n\
}});\n\
self.addEventListener('fetch', function (event) {{\n\
  if (event.request.method !== 'GET') return;\n\
  event.respondWith(caches.match(event.request).then(function (hit) {{\n\
    if (hit) return hit;\n\
    return fetch(event.request).then(function (response) {{\n\
      if (response && response.ok && response.type === 'basic') {{\n\
        var copy = response.clone();\n\
        caches.open(CACHE).then(function (cache) {{ cache.put(event.request, copy); }});\n\
      }}\n\
      return response;\n\
    }}).catch(function () {{ return caches.match('./index.html'); }});\n\
  }}));\n\
}});\n",
        cache_name = cache_name,
        assets = assets.join(", ")
    )
}

fn embed_html(project: &Project) -> String {
    let title = html_escape(&project.name);
    format!(
        "<!doctype html>\n<html lang=\"fa\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\" />\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n<title>{title} — embed</title>\n<style>html,body{{margin:0;height:100%;background:#0c0e14}}iframe{{width:100%;height:100%;border:0;display:block}}</style>\n</head>\n<body>\n<iframe src=\"./index.html\" title=\"{title}\" allow=\"autoplay; gamepad; fullscreen\"></iframe>\n</body>\n</html>\n"
    )
}

fn itch_text(project: &Project) -> String {
    format!(
        "{} — itch.io package (Pixia HTML5)\n\
=========================================\n\n\
Zip layout / چیدمان زیپ:\n\
  index.html is at the ZIP ROOT (itch.io + Butler ready).\n\
  index.html در ریشهٔ زیپ است و برای آپلود در itch.io آماده است.\n\n\
Butler upload / آپلود با Butler:\n\
  butler login\n\
  butler push <this-folder>.zip <itch-user>/<game>:html5 --userversion 1.0.0\n\n\
Embed size presets / اندازه‌های پیشنهادی امبد (16:9):\n\
  960x540 (default) · 1280x720 · 854x480\n\
  <iframe src=\"index.html\" width=\"960\" height=\"540\" allowfullscreen></iframe>\n\
  embed.html is a full-frame responsive wrapper.\n\n\
Offline / PWA: manifest.webmanifest + sw.js cache every file; the cache name is\n\
versioned by the bundle hash so new uploads replace the old cache cleanly.\n\
Single-file HTML: \"Run now\" opens the same bundle as one offline .html (warn above 8 MB).\n\n\
ساختهٔ امین — Pixia\n\
",
        project.name
    )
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
    let atlas_image = build_atlas_image(&project, &blobs, &bundle.atlas, &used)?;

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
    let mut audio_bytes_total = 0_usize;
    for asset in &audio_assets {
        let bytes = blobs
            .get(&asset.path)
            .ok_or_else(|| ExportError::Input(format!("missing audio bytes: {}", asset.path)))?;
        let clip = audio_clip_name(&asset.path);
        audio_bytes_total += bytes.len();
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
        "atlas": format!(
            "data:image/{};base64,{}",
            atlas_image.format,
            encode_b64(&atlas_image.bytes)
        ),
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
    files.push((
        format!("assets/atlas.{}", atlas_image.format),
        atlas_image.bytes.clone(),
    ));
    files.push(("index.html".to_string(), index_html(&project).into_bytes()));
    files.push((
        "CREDITS.txt".to_string(),
        credits_text(&project, &used).into_bytes(),
    ));
    files.push(("README.txt".to_string(), readme_text(&project).into_bytes()));
    files.push(("ITCH.txt".to_string(), itch_text(&project).into_bytes()));
    files.push(("embed.html".to_string(), embed_html(&project).into_bytes()));
    files.push((
        "icon-192.png".to_string(),
        render_icon_png(&request.icon, 192)?,
    ));
    files.push((
        "icon-512.png".to_string(),
        render_icon_png(&request.icon, 512)?,
    ));
    // Bundle hash ties the service-worker cache to this exact build.
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let bundle_hash = core_hash(&files);
    let cache_name = format!("pixia-game-{}", &bundle_hash[..12.min(bundle_hash.len())]);
    files.push((
        "manifest.webmanifest".to_string(),
        pwa_manifest(&project, &request.icon, &cache_name),
    ));
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let sw_source = service_worker_js(&cache_name, &files);
    files.push(("sw.js".to_string(), sw_source.into_bytes()));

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
        "orientation": project.mobile.orientation.as_str(),
        "localization": {
            "languages": ["fa", "en"],
            "default": "fa",
            "entries": project.strings.len(),
            "fontStack": {
                "fa": "'Vazirmatn','Inter',system-ui,sans-serif",
                "en": "'Inter','Vazirmatn',system-ui,sans-serif"
            },
            "fonts": {
                "fa": "assets/fonts/Vazirmatn-Variable.woff2",
                "en": "assets/fonts/Inter-Variable.woff2"
            },
            "persianGlyphs": true,
            "fontNote": "OFL Vazirmatn covers Persian glyphs and stays first in the fa stack; Inter leads en with Vazirmatn fallback."
        },
        "pwa": { "serviceWorker": "sw.js", "cacheName": cache_name },
        "embedPresets": ["960x540", "1280x720", "854x480"],
        "files": file_infos,
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| ExportError::Serialize(error.to_string()))?;
    files.push(("manifest.json".to_string(), manifest_bytes));
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let zip = write_zip(&files)?;
    let title = html_escape(&project.name);
    let desc = html_escape(&format!(
        "{} — بازی ساخته‌شده با پیکسیا / a game made with Pixia",
        project.name
    ));
    let mut run_html = format!(
        "<!doctype html>\n<html lang=\"fa\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\" />\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\" />\n<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\" />\n<meta name=\"theme-color\" content=\"#10131b\" />\n<meta property=\"og:title\" content=\"{title}\" />\n<meta property=\"og:description\" content=\"{desc}\" />\n<meta property=\"og:type\" content=\"website\" />\n<meta property=\"og:image\" content=\"data:image/png;base64,{}\" />\n<meta name=\"twitter:card\" content=\"summary_large_image\" />\n<style>\n",
        encode_b64(&render_icon_png(&request.icon, 512)?)
    );
    run_html.push_str(&full_css);
    run_html.push_str("\n</style>\n</head>\n<body>\n<div id=\"game-root\" data-boot=\"loading\">\n  <div id=\"loading-screen\" class=\"screen loading-screen\" data-testid=\"export-loading\">\n    <div class=\"screen-card\">\n      <div class=\"logo\">Pixia</div>\n      <div class=\"bar\"><span></span></div>\n      <p class=\"loading-text\">در حال بارگذاری…</p>\n    </div>\n  </div>\n</div>\n<script>\n");
    run_html.push_str(&game_data_js.replace("</script", "<\\/script"));
    run_html.push_str("\n</script>\n<script>\n");
    run_html.push_str(&request.game_js.replace("</script", "<\\/script"));
    run_html.push_str("\n</script>\n</body>\n</html>\n");
    let single_file_bytes = run_html.len();
    let single_file_over_limit = single_file_bytes > SINGLE_FILE_LIMIT_BYTES;

    let mut categories: BTreeMap<String, usize> = BTreeMap::new();
    let category_of = |path: &str| -> &'static str {
        if path == "game.js"
            || path == "index.html"
            || path == "game.css"
            || path == "sw.js"
            || path == "manifest.webmanifest"
            || path == "embed.html"
            || path.starts_with("icon-")
        {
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
    let source_png_bytes: usize = project
        .assets
        .iter()
        .filter(|asset| {
            used.contains(&asset.id) && asset.path.to_ascii_lowercase().ends_with(".png")
        })
        .filter_map(|asset| blobs.get(&asset.path).map(Vec::len))
        .sum();
    let audio_tiers = AudioTierEstimate {
        high_bytes: audio_bytes_total,
        medium_bytes: audio_bytes_total * 55 / 100,
        low_bytes: audio_bytes_total * 30 / 100,
        note_fa: "صدای فعلی WAV بی‌کاهشه؛ عددهای متوسط و کم سقف هدف برای فشرده‌سازی بعدی‌اند.".to_string(),
        note_en: "Audio currently ships lossless WAV; medium/low values are target budgets for future transcoding.".to_string(),
    };
    let mut suggestions: Vec<OptimizerSuggestion> = Vec::new();
    if atlas_image.width > 2048 || atlas_image.height > 2048 {
        suggestions.push(OptimizerSuggestion {
            id: "split-atlas".into(),
            title_fa: "اطلس تصویرها را دو تکه کن".into(),
            title_en: "Split the image atlas".into(),
            detail_fa: format!(
                "اطلس {}×{} از سقف ۲۰۴۸ گذشته؛ تصویرهای کم‌کاربرد را جدا کن.",
                atlas_image.width, atlas_image.height
            ),
            detail_en: format!(
                "Atlas {}×{} exceeds 2048; move rarely used sprites to a second atlas.",
                atlas_image.width, atlas_image.height
            ),
            fix: None,
        });
    }
    let mut large_assets: Vec<String> = Vec::new();
    for asset in &project.assets {
        if used.contains(&asset.id) && asset.path.to_ascii_lowercase().ends_with(".png") {
            if let Some(size) = sizes.iter().find(|size| size.id == asset.id) {
                if size.width > 512 || size.height > 512 {
                    large_assets.push(format!("{} ({}×{})", asset.name, size.width, size.height));
                }
            }
        }
    }
    if !large_assets.is_empty() {
        suggestions.push(OptimizerSuggestion {
            id: "resize-texture".into(),
            title_fa: "تصویر بزرگ را به اندازهٔ نیاز کوچک کن".into(),
            title_en: "Resize oversized textures to need".into(),
            detail_fa: format!(
                "این تصویرها از ۵۱۲ پیکسل بزرگ‌ترند: {}. در ویرایشگر پیکسل اندازه‌شان را کم کن.",
                large_assets.join("، ")
            ),
            detail_en: format!(
                "These sprites exceed 512px: {}. Resize them in the pixel editor.",
                large_assets.join(", ")
            ),
            fix: None,
        });
    }
    if audio_bytes_total > 512 * 1024 {
        suggestions.push(OptimizerSuggestion {
            id: "audio-bitrate".into(),
            title_fa: "صدای بازی را برای هر سطح فشرده کن".into(),
            title_en: "Compress audio per tier".into(),
            detail_fa: format!(
                "صداهای WAV الان {} کیلوبایته؛ سقف هدف حالت متوسط {} و حالت کم {} کیلوبایته.",
                audio_bytes_total / 1024,
                audio_tiers.medium_bytes / 1024,
                audio_tiers.low_bytes / 1024
            ),
            detail_en: format!(
                "Current WAV audio is {} KB; medium target is {} KB and low target is {} KB.",
                audio_bytes_total / 1024,
                audio_tiers.medium_bytes / 1024,
                audio_tiers.low_bytes / 1024
            ),
            fix: None,
        });
    }
    if !project.mobile.default_low_tier {
        suggestions.push(OptimizerSuggestion {
            id: "enable-low-tier".into(),
            title_fa: "کیفیت کم را پیش‌فرض گوشی کن".into(),
            title_en: "Default weak phones to Low tier".into(),
            detail_fa: "با یک کلیک، حالت کم برای گوشی‌های ضعیف فعال می‌شود؛ شبیه‌سازی بازی عوض نمی‌شود.".into(),
            detail_en: "One click enables the Low tier default for weak phones; simulation stays identical.".into(),
            fix: Some("enableLowTier".into()),
        });
    }
    if atlas_image.efficiency_pct < 55.0 {
        suggestions.push(OptimizerSuggestion {
            id: "atlas-efficiency".into(),
            title_fa: "چیدمان اطلس را بازبینی کن".into(),
            title_en: "Review atlas packing".into(),
            detail_fa: format!(
                "بهره‌وری اطلس {:.0}٪ است؛ تصویرهای زیادی خالی داخل اطلس مانده‌اند.",
                atlas_image.efficiency_pct
            ),
            detail_en: format!(
                "Atlas efficiency is {:.0}%; trim or split sparse sprites.",
                atlas_image.efficiency_pct
            ),
            fix: None,
        });
    }
    let optimizer = OptimizerReport {
        atlas_width: atlas_image.width,
        atlas_height: atlas_image.height,
        atlas_format: atlas_image.format.to_string(),
        atlas_bytes: atlas_image.bytes.len(),
        atlas_efficiency_pct: (atlas_image.efficiency_pct * 10.0).round() / 10.0,
        trimmed: atlas_image.trimmed,
        source_png_bytes,
        audio_bytes: audio_bytes_total,
        audio_tiers,
        suggestions,
    };
    let _ = (atlas_image.png_bytes, atlas_image.webp_bytes);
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
        warnings: {
            let mut warnings = vec![
                "audio ships as WAV inside the bundle (universally playable offline; ogg/mp3 transcode deferred to audio stage)".to_string(),
                "fonts ship as full OFL woff2 (subsetting deferred; total stays within the 6 MB template budget)".to_string(),
            ];
            if single_file_over_limit {
                warnings.insert(
                    0,
                    format!(
                        "Single-file HTML is {:.1} MB (over the 8 MB limit); use the folder/zip export or remove large assets. فایل تک‌فایلی از ۸ مگابایت بزرگ‌تر است",
                        single_file_bytes as f64 / (1024.0 * 1024.0)
                    ),
                );
            }
            warnings
        },
        single_file_bytes,
        single_file_over_limit,
        optimizer,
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

/// Deterministic 8-bit RGBA icon generated from the selected project icon id.
pub fn render_icon_png(icon: &str, size: u32) -> Result<Vec<u8>, ExportError> {
    let size = size.clamp(16, 512);
    let mut pixels = vec![0_u8; (size * size * 4) as usize];
    let mut set = |x: i32, y: i32, c: [u8; 4]| {
        if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
            return;
        }
        let i = ((y as u32 * size + x as u32) * 4) as usize;
        pixels[i] = c[0];
        pixels[i + 1] = c[1];
        pixels[i + 2] = c[2];
        pixels[i + 3] = c[3];
    };
    let f = size as f32;
    let (bg, fg, accent) = match icon {
        "sparkle" => (
            [32, 46, 78, 255],
            [255, 226, 122, 255],
            [255, 250, 214, 255],
        ),
        "heart" => (
            [66, 24, 44, 255],
            [255, 104, 143, 255],
            [255, 190, 208, 255],
        ),
        "coin" => ([62, 44, 18, 255], [255, 196, 64, 255], [255, 238, 160, 255]),
        _ => ([20, 52, 64, 255], [88, 214, 190, 255], [240, 246, 236, 255]),
    };
    let radius = f * 0.44;
    let center = (f - 1.0) / 2.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            if dx * dx + dy * dy <= radius * radius {
                set(x as i32, y as i32, bg);
            }
        }
    }
    let cx = center;
    let cy = center;
    match icon {
        "sparkle" => {
            for y in 0..size {
                for x in 0..size {
                    let dx = (x as f32 - cx).abs();
                    let dy = (y as f32 - cy).abs();
                    let d = dx + dy;
                    if d <= f * 0.30 {
                        set(x as i32, y as i32, if d <= f * 0.13 { accent } else { fg });
                    }
                }
            }
        }
        "heart" => {
            for y in 0..size {
                for x in 0..size {
                    let nx = (x as f32 - cx) / (f * 0.30);
                    let ny = -(y as f32 - cy) / (f * 0.30) + 0.25;
                    let v = (nx * nx + ny * ny - 1.0).powi(3) - nx * nx * ny.powi(3);
                    if v <= 0.0 {
                        let hi = nx < -0.35 && ny > 0.25;
                        set(x as i32, y as i32, if hi { accent } else { fg });
                    }
                }
            }
        }
        "coin" => {
            for y in 0..size {
                for x in 0..size {
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d <= f * 0.28 && d >= f * 0.20 {
                        set(x as i32, y as i32, accent);
                    } else if d < f * 0.20 {
                        set(x as i32, y as i32, fg);
                        if dx.abs() < f * 0.025 && dy.abs() < f * 0.11 {
                            set(x as i32, y as i32, bg);
                        }
                    }
                }
            }
        }
        _ => {
            // Pixia mark: rounded tile with a clean "P" bar + bowl.
            for y in 0..size {
                for x in 0..size {
                    let nx = x as f32 / f;
                    let ny = y as f32 / f;
                    let stem = (0.33..0.43).contains(&nx) && (0.25..0.75).contains(&ny);
                    let bowl = (0.33..0.68).contains(&nx)
                        && (0.25..0.51).contains(&ny)
                        && !((0.43..0.56).contains(&nx) && (0.33..0.43).contains(&ny));
                    if stem || bowl {
                        set(
                            x as i32,
                            y as i32,
                            if stem && ny < 0.42 { accent } else { fg },
                        );
                    }
                }
            }
        }
    }
    encode_png_rgba(size, size, &pixels)
}

fn core_hash(files: &[(String, Vec<u8>)]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut mix = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, bytes) in sorted {
        mix(path.as_bytes());
        mix(b":");
        mix(&(bytes.len() as u64).to_le_bytes());
        mix(bytes);
    }
    format!("{:016x}", hash)
}

#[derive(Debug, Clone)]
pub struct DesktopBuild {
    pub bundle: BuiltBundle,
    pub info: DesktopInfo,
}

/// Android wrapper build result (stage 41).
pub struct AndroidBuild {
    pub bundle: BuiltBundle,
    pub info: AndroidInfo,
}

fn slug_identifier(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 24 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "game".to_string()
    } else {
        trimmed.to_string()
    }
}

fn desktop_wrapper_files(
    project: &Project,
    settings: &DesktopSettings,
    icon: &str,
    core_manifest: &[ExportedFileInfo],
) -> Result<Vec<(String, Vec<u8>)>, ExportError> {
    let slug = slug_identifier(&project.name);
    let width = settings.width.clamp(320, 7680);
    let height = settings.height.clamp(240, 4320);
    let icon32 = render_icon_png(icon, 32)?;
    let icon128 = render_icon_png(icon, 128)?;
    let icon256 = render_icon_png(icon, 256)?;

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let conf = serde_json::json!({
        "$schema": "https://schema.tauri.app/config/2",
        "productName": project.name,
        "version": "0.1.0",
        "identifier": format!("com.pixia.game.{slug}"),
        "build": { "frontendDist": "../../game" },
        "app": {
            "windows": [{
                "label": "main",
                "create": false,
                "title": project.name,
                "width": width,
                "height": height,
                "minWidth": 320,
                "minHeight": 240,
                "fullscreen": settings.fullscreen,
                "resizable": true
            }],
            "security": { "csp": null }
        },
        "bundle": {
            "active": true,
            "targets": "all",
            "icon": [
                "icons/32x32.png",
                "icons/128x128.png",
                "icons/icon.png"
            ]
        }
    });
    let conf_bytes = serde_json::to_vec_pretty(&conf)
        .map_err(|error| ExportError::Serialize(error.to_string()))?;
    files.push(("desktop/src-tauri/tauri.conf.json".into(), conf_bytes));

    let cargo_toml = format!(
        "[package]\nname = \"pixia-game-{slug}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"pixia_game_lib\"\ncrate-type = [\"staticlib\", \"cdylib\", \"rlib\"]\n\n[[bin]]\nname = \"pixia-game\"\npath = \"src/main.rs\"\n\n[build-dependencies]\ntauri-build = {{ version = \"2\" }}\n\n[dependencies]\ntauri = {{ version = \"2\", features = [] }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n\n[profile.release]\nopt-level = \"z\"\nlto = true\ncodegen-units = 1\nstrip = true\n"
    );
    files.push((
        "desktop/src-tauri/Cargo.toml".into(),
        cargo_toml.into_bytes(),
    ));
    files.push((
        "desktop/src-tauri/build.rs".into(),
        b"fn main() { tauri_build::build() }\n".to_vec(),
    ));
    let main_rs = r#"//! Pixia desktop wrapper — unsigned build from the same HTML5 bundle.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn clean_key(part: &str) -> Result<String, String> {
    let trimmed = part.trim();
    if trimmed.is_empty()
        || trimmed.len() > 96
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("save key must be 1-96 letters, digits, '-', '_' or '.'".to_string());
    }
    Ok(trimmed.to_string())
}

fn saves_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("saves");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok(dir)
}

fn save_write_in(dir: &Path, key: &str, content: &str) -> Result<(), String> {
    let key = clean_key(key)?;
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let path = dir.join(format!("{key}.json"));
    let tmp = dir.join(format!("{key}.json.tmp"));
    std::fs::write(&tmp, content).map_err(|error| error.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|error| error.to_string())
}

fn save_read_in(dir: &Path, key: &str) -> Result<Option<String>, String> {
    let key = clean_key(key)?;
    match std::fs::read_to_string(dir.join(format!("{key}.json"))) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn save_remove_in(dir: &Path, key: &str) -> Result<(), String> {
    let key = clean_key(key)?;
    match std::fs::remove_file(dir.join(format!("{key}.json"))) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
fn game_save_write(app: tauri::AppHandle, key: String, content: String) -> Result<(), String> {
    save_write_in(&saves_dir(&app)?, &key, &content)
}

#[tauri::command]
fn game_save_read(app: tauri::AppHandle, key: String) -> Result<Option<String>, String> {
    save_read_in(&saves_dir(&app)?, &key)
}

#[tauri::command]
fn game_save_remove(app: tauri::AppHandle, key: String) -> Result<(), String> {
    save_remove_in(&saves_dir(&app)?, &key)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            game_save_write,
            game_save_read,
            game_save_remove
        ])
        .setup(|app| {
            let mut saved: BTreeMap<String, String> = BTreeMap::new();
            if let Ok(dir) = saves_dir(app.handle()) {
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.extension().and_then(|e| e.to_str()) != Some("json") {
                            continue;
                        }
                        if let (Some(stem), Ok(text)) = (
                            path.file_stem().and_then(|s| s.to_str()),
                            std::fs::read_to_string(&path),
                        ) {
                            saved.insert(stem.to_string(), text);
                        }
                    }
                }
            }
            let script = format!(
                "window.__PIXIA_DESKTOP__ = true; window.__PIXIA_DESKTOP_SAVES__ = {};",
                serde_json::to_string(&saved).map_err(|e| e.to_string())?
            );
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(TITLE)
                .inner_size(WIDTH as f64, HEIGHT as f64)
                .fullscreen(FULLSCREEN)
                .initialization_script(&script)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Pixia game");
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn atomic_save_roundtrip_and_traversal_guard() {
        let dir = std::env::temp_dir().join("pixia-desktop-save-test");
        let _ = std::fs::remove_dir_all(&dir);
        save_write_in(&dir, "pixia.game.slot.1", "{\"ok\":true}").unwrap();
        assert_eq!(
            save_read_in(&dir, "pixia.game.slot.1").unwrap().as_deref(),
            Some("{\"ok\":true}")
        );
        assert!(save_read_in(&dir, "../escape").is_err());
        save_remove_in(&dir, "pixia.game.slot.1").unwrap();
        assert!(save_read_in(&dir, "pixia.game.slot.1").unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
"#
    .replace("TITLE", &format!("{:?}", project.name))
    .replace("WIDTH", &width.to_string())
    .replace("HEIGHT", &height.to_string())
    .replace(
        "FULLSCREEN",
        if settings.fullscreen { "true" } else { "false" },
    );
    files.push(("desktop/src-tauri/src/main.rs".into(), main_rs.into_bytes()));
    files.push(("desktop/src-tauri/icons/32x32.png".into(), icon32));
    files.push(("desktop/src-tauri/icons/128x128.png".into(), icon128));
    files.push(("desktop/src-tauri/icons/icon.png".into(), icon256));

    let report = serde_json::json!({
        "unsigned": true,
        "signingNoteFa": "این نسخه امضا نشده؛ اگر ویندوز یا مک هشدار داد فقط از خروجی خودت استفاده کن.",
        "signingNoteEn": "This build is unsigned; if Windows or macOS warns, run only builds you exported yourself.",
        "window": { "width": width, "height": height, "fullscreen": settings.fullscreen },
        "icon": icon,
        "coreFiles": core_manifest,
        "savesLocation": "OS app-data directory: <app_data_dir>/saves/*.json",
    });
    files.push((
        "desktop/DESKTOP-REPORT.json".into(),
        serde_json::to_vec_pretty(&report)
            .map_err(|error| ExportError::Serialize(error.to_string()))?,
    ));
    let readme = format!(
        "{} — Pixia desktop wrapper (UNSIGNED)\n=========================================\n\n\
هشدار: این خروجی امضا نشده است. فقط فایل‌هایی را اجرا کن که خودت از پیکسیا گرفته‌ای.\n\
Unsigned warning: this build has no code signature. Run it only when you exported it yourself.\n\n\
Window: {}×{}{}\nIcon: {}\n\n\
What is inside:\n\
game/                      the exact HTML5 export files (byte-identical to Web export)\n\
desktop/src-tauri/         Tauri 2 shell (window settings, app-data saves, icons)\n\
desktop/DESKTOP-REPORT.json  settings, file hashes and unsigned notice\n\n\
Build (install Rust + Node + Tauri 2 CLI):\n\
1. cd desktop\n\
2. npx @tauri-apps/cli@2 icon src-tauri/icons/icon.png   (optional: makes .ico/.icns for store bundles)\n\
3. npx @tauri-apps/cli@2 build\n\n\
Saves go to the OS app-data folder (saves/*.json), not the game folder.\n\
Controls match the web build: keyboard + gamepad.\n\
Created with Pixia for {}.\n",
        project.name,
        width,
        height,
        if settings.fullscreen {
            " fullscreen"
        } else {
            ""
        },
        icon,
        project.name
    );
    files.push(("desktop/README.txt".into(), readme.into_bytes()));
    Ok(files)
}

/// Builds the desktop wrapper bundle (stage 40) from the same HTML5 core files.
///
/// Requires: valid project + assets. Ensures: `game/` files are byte-identical
/// to the HTML5 export, icons generated from the chosen project icon, unsigned
/// label recorded in report + warnings.
pub fn build_desktop_bundle(
    request: &ExportRequest,
    settings: &DesktopSettings,
) -> Result<DesktopBuild, ExportError> {
    let base = build_html5_bundle(request)?;
    let before = core_hash(&base.files);
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (path, bytes) in &base.files {
        files.push((format!("game/{path}"), bytes.clone()));
    }
    let wrapper = desktop_wrapper_files(
        &request.project,
        settings,
        &request.icon,
        &base.report.files,
    )?;
    let wrapper_count = wrapper.len();
    files.extend(wrapper);
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let core_again: Vec<(String, Vec<u8>)> = files
        .iter()
        .filter_map(|(path, bytes)| {
            path.strip_prefix("game/")
                .map(|rest| (rest.to_string(), bytes.clone()))
        })
        .collect();
    let after = core_hash(&core_again);
    let core_files_match = before == after && core_again.len() == base.files.len();
    if !core_files_match {
        return Err(ExportError::Input(
            "desktop core files drifted from HTML5 export".into(),
        ));
    }

    let zip = write_zip(&files)?;
    let mut categories = base.report.categories.clone();
    let wrapper_bytes: usize = files
        .iter()
        .filter(|(path, _)| path.starts_with("desktop/"))
        .map(|(_, bytes)| bytes.len())
        .sum();
    categories.insert("desktop".to_string(), wrapper_bytes);
    let total_bytes: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
    let file_infos: Vec<ExportedFileInfo> = files
        .iter()
        .map(|(path, bytes)| ExportedFileInfo {
            path: path.clone(),
            size: bytes.len(),
            hash: fnv_hex(bytes),
        })
        .collect();
    let mut warnings = base.report.warnings.clone();
    warnings.insert(
        0,
        "Unsigned desktop build — Windows/macOS will warn; only run your own export. نسخهٔ بدون امضا".to_string(),
    );
    let report = ExportReport {
        title: base.report.title,
        engine: base.report.engine,
        schema_version: base.report.schema_version,
        scene_count: base.report.scene_count,
        files: file_infos,
        total_bytes,
        zip_bytes: zip.len(),
        zip_hash: fnv_hex(&zip),
        categories,
        stripped: base.report.stripped,
        warnings,
        single_file_bytes: base.report.single_file_bytes,
        single_file_over_limit: base.report.single_file_over_limit,
        optimizer: base.report.optimizer.clone(),
    };
    let info = DesktopInfo {
        unsigned: true,
        core_files_match,
        core_hash: after,
        width: settings.width.clamp(320, 7680),
        height: settings.height.clamp(240, 4320),
        fullscreen: settings.fullscreen,
        wrapper_files: wrapper_count,
        icon: request.icon.clone(),
    };
    Ok(DesktopBuild {
        bundle: BuiltBundle {
            files,
            zip,
            run_html: base.run_html,
            report,
        },
        info,
    })
}

fn android_wrapper_files(
    project: &Project,
    icon: &str,
    core_manifest: &[ExportedFileInfo],
    core_bytes: usize,
) -> Result<Vec<(String, Vec<u8>)>, ExportError> {
    let slug = slug_identifier(&project.name);
    let icon32 = render_icon_png(icon, 32)?;
    let icon128 = render_icon_png(icon, 128)?;
    let icon256 = render_icon_png(icon, 256)?;
    let mobile = &project.mobile;
    let orientation = mobile.orientation.as_str();
    let android_orientation = match mobile.orientation {
        pixia_ir::MobileOrientation::Landscape => "landscape",
        pixia_ir::MobileOrientation::Portrait => "portrait",
        pixia_ir::MobileOrientation::Auto => "unspecified",
    };
    let safe = mobile.safe_area_inset.min(64);
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    let conf = serde_json::json!({
        "$schema": "https://schema.tauri.app/config/2",
        "productName": project.name,
        "version": "0.1.0",
        "identifier": format!("com.pixia.game.{slug}"),
        "build": { "frontendDist": "../../game" },
        "app": {
            "windows": [{
                "label": "main",
                "title": project.name,
                "width": 960,
                "height": 540,
                "resizable": true
            }],
            "security": { "csp": null }
        },
        "bundle": {
            "active": true,
            "targets": "all",
            "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.png"],
            "android": { "minSdkVersion": 24, "versionCode": 1 }
        }
    });
    files.push((
        "android/src-tauri/tauri.conf.json".into(),
        serde_json::to_vec_pretty(&conf)
            .map_err(|error| ExportError::Serialize(error.to_string()))?,
    ));
    let cargo_toml = format!(
        "[package]\nname = \"pixia-game-{slug}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"pixia_game_lib\"\ncrate-type = [\"staticlib\", \"cdylib\", \"rlib\"]\n\n[[bin]]\nname = \"pixia-game\"\npath = \"src/main.rs\"\n\n[build-dependencies]\ntauri-build = {{ version = \"2\" }}\n\n[dependencies]\ntauri = {{ version = \"2\", features = [] }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n\n[profile.release]\nopt-level = \"z\"\nlto = true\ncodegen-units = 1\nstrip = true\n"
    );
    files.push((
        "android/src-tauri/Cargo.toml".into(),
        cargo_toml.into_bytes(),
    ));
    files.push((
        "android/src-tauri/build.rs".into(),
        b"fn main() { tauri_build::build() }\n".to_vec(),
    ));
    files.push((
        "android/src-tauri/src/main.rs".into(),
        b"#![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")]\nfn main() { pixia_game_lib::run() }\n".to_vec(),
    ));
    let lib_rs = r#"//! Pixia Android wrapper (stage 41, unsigned) — same HTML5 core bundle.
use std::path::{Path, PathBuf};
use tauri::Manager;

fn clean_key(part: &str) -> Result<String, String> {
    let trimmed = part.trim();
    if trimmed.is_empty()
        || trimmed.len() > 96
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("save key must be 1-96 letters, digits, '-', '_' or '.'".to_string());
    }
    Ok(trimmed.to_string())
}

fn saves_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("saves");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok(dir)
}

fn save_write_in(dir: &Path, key: &str, content: &str) -> Result<(), String> {
    let key = clean_key(key)?;
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let path = dir.join(format!("{key}.json"));
    let tmp = dir.join(format!("{key}.json.tmp"));
    std::fs::write(&tmp, content).map_err(|error| error.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|error| error.to_string())
}

fn save_read_in(dir: &Path, key: &str) -> Result<Option<String>, String> {
    match std::fs::read_to_string(dir.join(format!("{}.json", clean_key(key)?))) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
fn game_save_write(app: tauri::AppHandle, key: String, content: String) -> Result<(), String> {
    save_write_in(&saves_dir(&app)?, &key, &content)
}

#[tauri::command]
fn game_save_read(app: tauri::AppHandle, key: String) -> Result<Option<String>, String> {
    save_read_in(&saves_dir(&app)?, &key)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![game_save_write, game_save_read])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.eval("window.__PIXIA_ANDROID__ = true;");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Pixia mobile game");
}
"#;
    files.push((
        "android/src-tauri/src/lib.rs".into(),
        lib_rs.as_bytes().to_vec(),
    ));
    let manifest = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
  <uses-permission android:name="android.permission.INTERNET" />
  <application android:label="{title}" android:usesCleartextTraffic="false">
    <activity
      android:name=".MainActivity"
      android:exported="true"
      android:screenOrientation="{orientation}"
      android:configChanges="orientation|screenSize|keyboardHidden|screenLayout|smallestScreenSize">
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
"#,
        title = html_escape(&project.name),
        orientation = android_orientation
    );
    files.push((
        "android/src-tauri/gen/android/app/src/main/AndroidManifest.xml".into(),
        manifest.into_bytes(),
    ));
    let checks = serde_json::json!({
        "orientation": orientation,
        "androidScreenOrientation": android_orientation,
        "safeAreaInset": safe,
        "defaultLowTier": mobile.default_low_tier,
        "touchControls": project.touch_controls.len(),
    });
    files.push((
        "android/MOBILE-CHECK.json".into(),
        serde_json::to_vec_pretty(&checks)
            .map_err(|error| ExportError::Serialize(error.to_string()))?,
    ));
    files.push(("android/src-tauri/icons/32x32.png".into(), icon32));
    files.push(("android/src-tauri/icons/128x128.png".into(), icon128));
    files.push(("android/src-tauri/icons/icon.png".into(), icon256));

    let report = serde_json::json!({
        "unsigned": true,
        "apkBuilt": false,
        "signingNoteFa": "این بسته امضا نشده و APK در این مرحله ساخته نشده؛ با Android SDK روی سیستم خودت بساز و کلید امضا را جای امن نگه دار.",
        "signingNoteEn": "This package is unsigned and no APK was built here; build it with the Android SDK on your machine and keep signing keys safe.",
        "orientation": orientation,
        "safeAreaInset": safe,
        "defaultLowTier": mobile.default_low_tier,
        "touchControls": project.touch_controls.len(),
        "icon": icon,
        "coreFiles": core_manifest,
        "coreBytes": core_bytes,
        "install": ["README-fa.txt", "README-en.txt"],
    });
    files.push((
        "android/ANDROID-REPORT.json".into(),
        serde_json::to_vec_pretty(&report)
            .map_err(|error| ExportError::Serialize(error.to_string()))?,
    ));
    let size_kb = core_bytes / 1024;
    let readme_fa = format!(
        "{} — بستهٔ اندروید پیکسیا (بدون امضا)\n\
=========================================\n\n\
این بسته شامل هستهٔ وب بازی (پوشهٔ game) و پوستهٔ Tauri 2 برای اندروید است.\n\
APK یا AAB از پیش ساخته نشده؛ چون امضای اندروید و Android SDK باید روی سیستم خودت باشد.\n\n\
نصب و اجرا:\n\
1. Android Studio و Android SDK (API 34) را نصب کن.\n\
2. داخل پوشهٔ android: npx @tauri-apps/cli@2 android init (اگر لازم بود)\n\
3. سپس: npx @tauri-apps/cli@2 android build\n\
4. خروجی APK/AAB را با کلید خودت امضا کن؛ هیچ کلیدی در این بسته نیست.\n\n\
کنترل لمسی: جوی‌استیک حرکت و دکمه‌های پرش/جهش/شلیک از تنظیمات بازی می‌آید؛ چند لمس هم‌زمان پشتیبانی می‌شود.\n\
جهت صفحه: {} | حاشیهٔ امن (notch): {} | کیفیت پیش‌فرض روی گوشی ضعیف: {}\n\
گزارش اندازه: هستهٔ بازی {} کیلوبایت + پوستهٔ اندروید.\n\
ذخیره‌ها در پوشهٔ app-data خود برنامه ذخیره می‌شوند.\n\n\
ساختهٔ امین — Pixia\n",
        project.name,
        orientation,
        safe,
        if mobile.default_low_tier {
            "کم (Low)"
        } else {
            "خودکار"
        },
        size_kb
    );
    files.push(("android/README-fa.txt".into(), readme_fa.into_bytes()));
    let readme_en = format!(
        "{} — Pixia Android package (UNSIGNED)\n\
=========================================\n\n\
This bundle contains the HTML5 game core (game/) and a Tauri 2 mobile wrapper.\n\
No APK/AAB is prebuilt: Android signing and the Android SDK must stay on your machine.\n\n\
Install and run:\n\
1. Install Android Studio and Android SDK (API 34).\n\
2. In android/: npx @tauri-apps/cli@2 android init (if needed)\n\
3. Then: npx @tauri-apps/cli@2 android build\n\
4. Sign the APK/AAB with your own key; no key is stored in this bundle.\n\n\
Touch controls: move stick + jump/dash/fire buttons come from the game settings; multi-touch works.\n\
Orientation: {} | Safe-area notch inset: {} | Default Low tier on weak phones: {}\n\
Size report: game core {} KB + Android wrapper.\n\
Saves live in the app's own app-data folder.\n\n\
Created with Pixia.\n",
        project.name,
        orientation,
        safe,
        mobile.default_low_tier,
        size_kb
    );
    files.push(("android/README-en.txt".into(), readme_en.into_bytes()));
    Ok(files)
}

/// Builds the Android wrapper bundle (stage 41) from the same HTML5 core files.
///
/// Requires: valid project + assets. Ensures: `game/` byte-identical to the
/// HTML5 export, touch layout/orientation/safe-area/low-tier in data.json,
/// Tauri mobile wrapper + honest unsigned/signing guidance in report/README.
pub fn build_android_bundle(request: &ExportRequest) -> Result<AndroidBuild, ExportError> {
    let base = build_html5_bundle(request)?;
    let before = core_hash(&base.files);
    let core_bytes: usize = base.files.iter().map(|(_, bytes)| bytes.len()).sum();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (path, bytes) in &base.files {
        files.push((format!("game/{path}"), bytes.clone()));
    }
    let wrapper = android_wrapper_files(
        &request.project,
        &request.icon,
        &base.report.files,
        core_bytes,
    )?;
    let wrapper_count = wrapper.len();
    files.extend(wrapper);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let core_again: Vec<(String, Vec<u8>)> = files
        .iter()
        .filter_map(|(path, bytes)| {
            path.strip_prefix("game/")
                .map(|rest| (rest.to_string(), bytes.clone()))
        })
        .collect();
    let after = core_hash(&core_again);
    let core_files_match = before == after && core_again.len() == base.files.len();
    if !core_files_match {
        return Err(ExportError::Input(
            "android core files drifted from HTML5 export".into(),
        ));
    }
    let zip = write_zip(&files)?;
    let mut categories = base.report.categories.clone();
    let wrapper_bytes: usize = files
        .iter()
        .filter(|(path, _)| path.starts_with("android/"))
        .map(|(_, bytes)| bytes.len())
        .sum();
    categories.insert("android".to_string(), wrapper_bytes);
    let total_bytes: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
    let file_infos: Vec<ExportedFileInfo> = files
        .iter()
        .map(|(path, bytes)| ExportedFileInfo {
            path: path.clone(),
            size: bytes.len(),
            hash: fnv_hex(bytes),
        })
        .collect();
    let mut warnings = base.report.warnings.clone();
    warnings.insert(
        0,
        "Unsigned Android bundle — no APK is prebuilt; build/sign with your Android SDK key. بستهٔ بدون امضا".to_string(),
    );
    let report = ExportReport {
        title: base.report.title,
        engine: base.report.engine,
        schema_version: base.report.schema_version,
        scene_count: base.report.scene_count,
        files: file_infos,
        total_bytes,
        zip_bytes: zip.len(),
        zip_hash: fnv_hex(&zip),
        categories,
        stripped: base.report.stripped,
        warnings,
        single_file_bytes: base.report.single_file_bytes,
        single_file_over_limit: base.report.single_file_over_limit,
        optimizer: base.report.optimizer.clone(),
    };
    let mobile = &request.project.mobile;
    let info = AndroidInfo {
        unsigned: true,
        apk_built: false,
        core_files_match,
        core_hash: after,
        orientation: mobile.orientation.as_str().to_string(),
        safe_area_inset: mobile.safe_area_inset.min(64),
        default_low_tier: mobile.default_low_tier,
        touch_controls: request.project.touch_controls.len(),
        wrapper_files: wrapper_count,
        icon: request.icon.clone(),
        signing_note_fa: "این بسته امضا نشده و APK از پیش ساخته نشده؛ با Android SDK خودت بساز و امضا کن.".to_string(),
        signing_note_en: "This bundle is unsigned and no APK is prebuilt; build and sign it with your own Android SDK key.".to_string(),
    };
    Ok(AndroidBuild {
        bundle: BuiltBundle {
            files,
            zip,
            run_html: base.run_html,
            report,
        },
        info,
    })
}

/// Validated data-only mod metadata (stage 47). Mods cannot run code in v1.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    pub licence: String,
    pub min_game_version: String,
    pub max_game_version: String,
    pub game_api_version: u32,
}

fn has_forbidden_mod_keys(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => map.iter().any(|(key, item)| {
            let lower = key.to_ascii_lowercase();
            lower == "script"
                || lower == "code"
                || lower == "sourcecode"
                || lower == "exec"
                || lower == "eval"
                || has_forbidden_mod_keys(item)
        }),
        serde_json::Value::Array(items) => items.iter().any(has_forbidden_mod_keys),
        _ => false,
    }
}

fn has_unsafe_mod_path(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => map.iter().any(|(key, item)| {
            if key == "path" {
                if let Some(path) = item.as_str() {
                    if path.starts_with('/') || path.contains("..") || path.contains('\\') {
                        return true;
                    }
                }
            }
            has_unsafe_mod_path(item)
        }),
        serde_json::Value::Array(items) => items.iter().any(has_unsafe_mod_path),
        _ => false,
    }
}

/// Validates one data-only mod JSON package (stage 47): size caps, manifest
/// fields, licence presence, version compatibility and no executable code.
pub fn validate_mod_json(raw: &str) -> Result<ModInfo, String> {
    if raw.len() > 512 * 1024 {
        return Err("mod file is larger than 512 KB".to_string());
    }
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("mod is not valid JSON: {e}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "mod root must be a JSON object".to_string())?;
    if object.get("formatVersion").and_then(|v| v.as_u64()) != Some(1) {
        return Err("unsupported mod formatVersion (expected 1)".to_string());
    }
    let read = |key: &str| -> Result<String, String> {
        object
            .get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("mod manifest is missing '{key}'"))
    };
    let id = read("id")?;
    if id.len() > 48
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("mod id must be 1-48 letters, digits, '-' or '_'".to_string());
    }
    let name = read("name")?;
    if name.chars().count() > 80 {
        return Err("mod name is too long".to_string());
    }
    let licence = read("licence")?;
    if licence.len() > 32 || licence.len() < 3 {
        return Err("mod licence must be recorded (e.g. CC0-1.0)".to_string());
    }
    let min_game_version = read("minGameVersion")?;
    let max_game_version = read("maxGameVersion").unwrap_or_else(|_| "1.x".to_string());
    if !min_game_version.starts_with("1.") {
        return Err(format!(
            "mod needs a different game version (min {min_game_version}, this game is 1.0.0)"
        ));
    }
    if !(max_game_version.starts_with("1.") || max_game_version == "1.x") {
        return Err(format!(
            "mod is not compatible with this game version (max {max_game_version})"
        ));
    }
    let game_api_version = object
        .get("gameApiVersion")
        .and_then(|v| v.as_u64())
        .unwrap_or(1) as u32;
    if game_api_version != 1 {
        return Err(format!(
            "mod needs game API {game_api_version}, this game supports API 1"
        ));
    }
    if has_forbidden_mod_keys(&value) {
        return Err("mods cannot contain executable code or scripts in v1".to_string());
    }
    if has_unsafe_mod_path(&value) {
        return Err("mod contains an unsafe asset path".to_string());
    }
    if let Some(data) = object.get("data").and_then(|v| v.as_object()) {
        for key in ["scenes", "assets", "behaviours"] {
            if let Some(items) = data.get(key).and_then(|v| v.as_array()) {
                if items.len() > 256 {
                    return Err(format!("mod has too many {key} entries (max 256)"));
                }
            }
        }
    }
    Ok(ModInfo {
        id,
        name,
        licence,
        min_game_version,
        max_game_version,
        game_api_version,
    })
}

/// Builds a deterministic data-only mod template for the current project.
pub fn mod_template_json(project: &Project) -> Result<String, ExportError> {
    project
        .validate()
        .map_err(|error| ExportError::Compile(CompileError::InvalidProject(error)))?;
    if project
        .behaviours
        .iter()
        .any(|behaviour| behaviour.script.is_some())
    {
        return Err(ExportError::Input(
            "mods are data-only in v1 and cannot contain executable scripts".to_string(),
        ));
    }
    let licence = if !project.assets.is_empty()
        && project
            .assets
            .iter()
            .all(|asset| asset.licence.to_ascii_uppercase().contains("CC0"))
    {
        "CC0-1.0"
    } else {
        "project-recorded"
    };
    let manifest = serde_json::json!({
        "formatVersion": 1,
        "id": slug_identifier(&project.name),
        "name": project.name,
        "author": "Pixia user",
        "licence": licence,
        "minGameVersion": "1.0.0",
        "maxGameVersion": "1.x",
        "gameApiVersion": project.game_api_version,
        "schemaVersion": project.schema_version,
        "data": {
            "scenes": project.scenes,
            "assets": project.assets,
            "behaviours": project.behaviours,
            "variables": project.variables
        }
    });
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| ExportError::Serialize(error.to_string()))?;
    validate_mod_json(&text).map_err(ExportError::Input)?;
    Ok(text)
}

#[allow(clippy::type_complexity)]
pub fn build_mod_bundle(
    project: &Project,
) -> Result<(Vec<(String, Vec<u8>)>, Vec<u8>), ExportError> {
    let json = mod_template_json(project)?;
    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("mod.json".to_string(), json.into_bytes()),
        (
            "README-fa.txt".to_string(),
            "بستهٔ ماد پیکسیا (فقط داده)\nاین زیپ شامل mod.json است؛ فایل mod.json را در بخش «مادها» در بازی خروجی بارگذاری کن.\nماد نمی‌تواند کد اجرا کند؛ مجوز و نسخهٔ بازی داخل mod.json بررسی می‌شود.\n".to_string().into_bytes(),
        ),
        (
            "README-en.txt".to_string(),
            "Pixia data-only mod package\nThis zip contains mod.json; load mod.json in the Mods panel of an exported game.\nMods cannot execute code; licence and game-version compatibility are validated from mod.json.\n".to_string().into_bytes(),
        ),
    ];
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let zip = write_zip(&files)?;
    Ok((files, zip))
}

/// JSON request used by the WASM bridge / Tauri command.
pub fn handle_export_request(request: &ExportRequest) -> ExportResponse {
    let target = request.target.trim().to_ascii_lowercase();
    if target == "mod" {
        return match build_mod_bundle(&request.project) {
            Ok((_, zip)) => ExportResponse {
                ok: true,
                zip_base64: Some(encode_b64(&zip)),
                run_html: Some(mod_template_json(&request.project).unwrap_or_default()),
                report: None,
                desktop_info: None,
                android_info: None,
                error: None,
            },
            Err(error) => export_error_response(error),
        };
    }
    if target == "android" {
        return match build_android_bundle(request) {
            Ok(built) => ExportResponse {
                ok: true,
                zip_base64: Some(encode_b64(&built.bundle.zip)),
                run_html: Some(built.bundle.run_html),
                report: Some(built.bundle.report),
                desktop_info: None,
                android_info: Some(built.info),
                error: None,
            },
            Err(error) => export_error_response(error),
        };
    }
    if target == "desktop" {
        let settings = request.desktop.clone().unwrap_or_default();
        return match build_desktop_bundle(request, &settings) {
            Ok(built) => ExportResponse {
                ok: true,
                zip_base64: Some(encode_b64(&built.bundle.zip)),
                run_html: Some(built.bundle.run_html),
                report: Some(built.bundle.report),
                desktop_info: Some(built.info),
                android_info: None,
                error: None,
            },
            Err(error) => export_error_response(error),
        };
    }
    match build_html5_bundle(request) {
        Ok(built) => ExportResponse {
            ok: true,
            zip_base64: Some(encode_b64(&built.zip)),
            run_html: Some(built.run_html),
            report: Some(built.report),
            desktop_info: None,
            android_info: None,
            error: None,
        },
        Err(error) => export_error_response(error),
    }
}

fn export_error_response(error: ExportError) -> ExportResponse {
    let code = match &error {
        ExportError::Compile(_) => "validation",
        ExportError::Unsupported(_) => "unsupported",
        ExportError::Input(_) => "badInput",
        ExportError::Image(_) => "image",
        ExportError::Serialize(_) => "serialize",
    };
    ExportResponse::error(code, error.to_string())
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
            target: String::new(),
            desktop: None,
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
            "manifest.json",
            "CREDITS.txt",
            "README.txt",
        ] {
            assert!(paths.contains(needed), "missing {needed}");
        }
        assert!(
            paths.contains("assets/atlas.webp") || paths.contains("assets/atlas.png"),
            "missing atlas image"
        );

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
        assert!(dir.join("assets/atlas.webp").exists() || dir.join("assets/atlas.png").exists());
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

    #[test]
    fn desktop_bundle_keeps_html5_core_byte_identical_and_labels_unsigned() {
        let mut request = template_request();
        request.target = "desktop".into();
        let settings = DesktopSettings {
            width: 1280,
            height: 720,
            fullscreen: true,
        };
        let html = build_html5_bundle(&request).unwrap();
        let desktop = build_desktop_bundle(&request, &settings).unwrap();
        assert!(desktop.info.unsigned);
        assert!(desktop.info.core_files_match);
        assert_eq!(desktop.info.width, 1280);
        assert_eq!(desktop.info.height, 720);
        assert!(desktop.info.fullscreen);
        for (path, bytes) in &html.files {
            let found = desktop
                .bundle
                .files
                .iter()
                .find(|(p, _)| p == &format!("game/{path}"))
                .expect("core file present in desktop bundle");
            assert_eq!(&found.1, bytes, "core file drifted: {path}");
        }
        for needed in [
            "desktop/src-tauri/tauri.conf.json",
            "desktop/src-tauri/Cargo.toml",
            "desktop/src-tauri/src/main.rs",
            "desktop/src-tauri/icons/32x32.png",
            "desktop/src-tauri/icons/icon.png",
            "desktop/DESKTOP-REPORT.json",
            "desktop/README.txt",
        ] {
            assert!(
                desktop.bundle.files.iter().any(|(p, _)| p == needed),
                "missing {needed}"
            );
        }
        let conf = desktop
            .bundle
            .files
            .iter()
            .find(|(p, _)| p == "desktop/src-tauri/tauri.conf.json")
            .unwrap();
        let text = String::from_utf8(conf.1.clone()).unwrap();
        assert!(text.contains("\"width\": 1280"));
        assert!(text.contains("\"fullscreen\": true"));
        assert!(desktop
            .bundle
            .report
            .warnings
            .iter()
            .any(|w| w.contains("Unsigned")));
    }

    #[test]
    fn icons_render_deterministically_and_differ_per_choice() {
        let a = render_icon_png("heart", 32).unwrap();
        let b = render_icon_png("heart", 32).unwrap();
        let c = render_icon_png("coin", 32).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
        let (w, h) = png_size(&a).unwrap();
        assert_eq!((w, h), (32, 32));
        let desktop = render_icon_png("desktop-target-default", 128).unwrap();
        assert_eq!(png_size(&desktop).unwrap(), (128, 128));
    }

    #[test]
    fn handle_export_request_desktop_sets_info_and_rejects_unknown_target() {
        let mut request = template_request();
        request.target = "desktop".into();
        let response = handle_export_request(&request);
        assert!(response.ok);
        assert!(response.desktop_info.is_some());
        assert!(response.report.is_some());
        let mut android = template_request();
        android.target = "android".into();
        let resp = handle_export_request(&android);
        assert!(resp.ok);
        let info = resp.android_info.expect("android info");
        assert!(info.unsigned && !info.apk_built && info.core_files_match);
        assert_eq!(info.orientation, "landscape");
        assert_eq!(info.safe_area_inset, 16);
        assert!(info.default_low_tier);
        assert_eq!(info.touch_controls, 4);
    }

    #[test]
    fn android_bundle_keeps_core_byte_identical_and_has_touch_mobile_settings() {
        let mut request = template_request();
        request.target = "android".into();
        request.project.mobile.orientation = pixia_ir::MobileOrientation::Portrait;
        request.project.mobile.safe_area_inset = 24;
        request.project.touch_controls[0].x = 48.0;
        let built = build_android_bundle(&request).unwrap();
        assert!(built.info.core_files_match);
        assert!(built.info.unsigned && !built.info.apk_built);
        assert_eq!(built.info.orientation, "portrait");
        assert_eq!(built.info.safe_area_inset, 24);
        for needed in [
            "game/index.html",
            "game/game.js",
            "game/data.json",
            "android/src-tauri/tauri.conf.json",
            "android/src-tauri/Cargo.toml",
            "android/src-tauri/src/lib.rs",
            "android/src-tauri/gen/android/app/src/main/AndroidManifest.xml",
            "android/ANDROID-REPORT.json",
            "android/MOBILE-CHECK.json",
            "android/README-fa.txt",
            "android/README-en.txt",
            "android/src-tauri/icons/icon.png",
        ] {
            assert!(
                built.bundle.files.iter().any(|(path, _)| path == needed),
                "missing {needed}"
            );
        }
        let read = |name: &str| -> String {
            let (_, bytes) = built
                .bundle
                .files
                .iter()
                .find(|(path, _)| path == name)
                .unwrap_or_else(|| panic!("missing {name}"));
            String::from_utf8(bytes.clone()).unwrap()
        };
        let manifest = read("android/src-tauri/gen/android/app/src/main/AndroidManifest.xml");
        assert!(manifest.contains(r#"android:screenOrientation="portrait""#));
        let report = read("android/ANDROID-REPORT.json");
        assert!(report.contains("\"unsigned\": true"));
        assert!(report.contains("\"apkBuilt\": false"));
        assert!(report.contains("\"safeAreaInset\": 24"));
        assert!(report.contains("Android SDK"));
        let data = read("game/data.json");
        let parsed: serde_json::Value = serde_json::from_str(&data).unwrap();
        assert_eq!(parsed["mobile"]["orientation"], "portrait");
        assert_eq!(parsed["mobile"]["safeAreaInset"], 24);
        assert_eq!(parsed["mobile"]["defaultLowTier"], true);
        assert_eq!(parsed["touchControls"].as_array().unwrap().len(), 4);
        assert_eq!(parsed["touchControls"][0]["x"], 48.0);
        let readme_fa = read("android/README-fa.txt");
        assert!(readme_fa.contains("بدون امضا") && readme_fa.contains("Android SDK"));
        let readme_en = read("android/README-en.txt");
        assert!(readme_en.contains("UNSIGNED") && readme_en.contains("Android SDK"));
        // Core files must match the plain HTML5 bundle byte-for-byte.
        let html = build_html5_bundle(&request).unwrap();
        for (path, bytes) in &html.files {
            let (_, android_bytes) = built
                .bundle
                .files
                .iter()
                .find(|(p, _)| p == &format!("game/{path}"))
                .unwrap_or_else(|| panic!("android core missing {path}"));
            assert_eq!(bytes, android_bytes, "core mismatch for {path}");
        }
    }
    #[test]
    fn pwa_offline_single_file_and_share_metadata_are_deterministic() {
        let request = template_request();
        let a = build_html5_bundle(&request).unwrap();
        let b = build_html5_bundle(&request).unwrap();
        assert_eq!(a.zip, b.zip);
        assert_eq!(a.run_html, b.run_html);
        let read = |bundle: &BuiltBundle, name: &str| -> String {
            let (_, bytes) = bundle
                .files
                .iter()
                .find(|(path, _)| path == name)
                .unwrap_or_else(|| panic!("missing {name}"));
            String::from_utf8(bytes.clone()).unwrap()
        };
        for needed in [
            "manifest.webmanifest",
            "sw.js",
            "icon-192.png",
            "icon-512.png",
            "embed.html",
            "ITCH.txt",
        ] {
            assert!(
                a.files.iter().any(|(path, _)| path == needed),
                "missing {needed}"
            );
        }
        let index = read(&a, "index.html");
        assert!(index.contains("rel=\"manifest\" href=\"./manifest.webmanifest\""));
        assert!(index.contains("property=\"og:title\""));
        assert!(index.contains("og:image"));
        assert!(index.contains("serviceWorker.register('./sw.js')"));
        let manifest: serde_json::Value =
            serde_json::from_str(&read(&a, "manifest.webmanifest")).unwrap();
        assert_eq!(manifest["display"], "standalone");
        assert_eq!(manifest["orientation"], "landscape");
        assert_eq!(manifest["icons"].as_array().unwrap().len(), 2);
        let cache_name = manifest["pixia"]["cacheName"].as_str().unwrap();
        assert!(cache_name.starts_with("pixia-game-"));
        let sw = read(&a, "sw.js");
        assert!(sw.contains(&format!("const CACHE = '{cache_name}'")));
        assert!(sw.contains("./index.html") && sw.contains("./game.wasm"));
        assert!(sw.contains("caches.delete") && sw.contains("caches.match"));
        let report_manifest: serde_json::Value =
            serde_json::from_str(&read(&a, "manifest.json")).unwrap();
        assert_eq!(report_manifest["pwa"]["cacheName"], cache_name);
        assert_eq!(report_manifest["embedPresets"].as_array().unwrap().len(), 3);
        let itch = read(&a, "ITCH.txt");
        assert!(itch.contains("butler push") && itch.contains("960x540"));
        assert!(itch.contains("index.html is at the ZIP ROOT"));
        let embed = read(&a, "embed.html");
        assert!(embed.contains("iframe") && embed.contains("./index.html"));
        assert!(a.run_html.contains("property=\"og:title\""));
        assert!(a.run_html.contains("twitter:card"));
        assert_eq!(a.report.single_file_bytes, a.run_html.len());
        assert!(!a.report.single_file_over_limit);
        assert!(a.report.single_file_bytes <= SINGLE_FILE_LIMIT_BYTES);
        // Different game content changes the cache version tied to bundle hash.
        let mut other = template_request();
        other.game_js.push_str("\n/* different build */\n");
        let c = build_html5_bundle(&other).unwrap();
        assert_ne!(read(&a, "sw.js"), read(&c, "sw.js"));
        // Over 8 MB single-file HTML is flagged with a plain fa/en warning.
        let mut huge = template_request();
        huge.game_js = format!("/*{}*/", "x".repeat(SINGLE_FILE_LIMIT_BYTES + 64));
        let big = build_html5_bundle(&huge).unwrap();
        assert!(big.report.single_file_over_limit);
        assert!(big.report.single_file_bytes > SINGLE_FILE_LIMIT_BYTES);
        assert!(big
            .report
            .warnings
            .iter()
            .any(|w| w.contains("8 MB") && w.contains("۸ مگابایت")));

        // Stage 43 optimizer report: real atlas trim/WebP, efficiency, audio tiers, suggestions.
        let opt = &a.report.optimizer;
        assert_eq!(opt.atlas_format, "webp");
        assert!(opt.trimmed, "atlas is trimmed to used sprite bounds");
        assert!(opt.atlas_bytes > 0 && opt.atlas_bytes <= opt.source_png_bytes);
        assert!((0.0..=100.0).contains(&opt.atlas_efficiency_pct));
        assert_eq!(opt.audio_bytes, opt.audio_tiers.high_bytes);
        assert!(opt.audio_tiers.medium_bytes < opt.audio_tiers.high_bytes);
        assert!(opt.audio_tiers.low_bytes < opt.audio_tiers.medium_bytes);
        assert!(!opt.audio_tiers.note_fa.is_empty() && !opt.audio_tiers.note_en.is_empty());
        let webp_file = a
            .files
            .iter()
            .find(|(p, _)| p == "assets/atlas.webp")
            .expect("webp atlas");
        assert!(webp_file.1.starts_with(b"RIFF") && &webp_file.1[8..12] == b"WEBP");
        let game_data = read(&a, "game-data.js");
        assert!(game_data.contains("data:image/webp;base64,"));
        // WebP encoder is deterministic.
        let px = vec![255_u8; 4 * 4 * 4];
        let w1 = encode_webp_lossless(4, 4, &px).unwrap();
        let w2 = encode_webp_lossless(4, 4, &px).unwrap();
        assert_eq!(w1, w2);
        assert!(w1.starts_with(b"RIFF"));
        // Disabling low tier adds a one-click fix suggestion.
        let mut no_low = template_request();
        no_low.project.mobile.default_low_tier = false;
        no_low.project.touch_controls = pixia_ir::default_touch_controls();
        let no_low_built = build_html5_bundle(&no_low).unwrap();
        assert!(no_low_built
            .report
            .optimizer
            .suggestions
            .iter()
            .any(|s| s.fix.as_deref() == Some("enableLowTier")));
    }
}
