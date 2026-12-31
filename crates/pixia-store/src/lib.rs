//! Project persistence core (docs/03): schema migration, atomic incremental
//! save, crash recovery, thumbnails, deterministic project zip export/import.
//!
//! All validation/migration/zip logic lives here in Rust; the UI only moves
//! bytes and asks for work. No half-written project is ever reported as saved,
//! and malformed zips/projects return typed errors instead of panicking.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use pixia_ir::Project;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub mod updater;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub const CURRENT_SCHEMA_VERSION: u32 = 19;
pub const MAX_ZIP_ENTRIES: usize = 256;
pub const MAX_ZIP_TOTAL_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_ZIP_FILE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_PROJECT_JSON_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_THUMBNAIL_INPUT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("project JSON is not valid: {0}")]
    Json(String),
    #[error("project schema version {0} is newer than this Pixia ({1})")]
    UnsupportedSchema(u32, u32),
    #[error("project is invalid: {0}")]
    InvalidProject(String),
    #[error("archive error: {0}")]
    Zip(String),
    #[error("unsafe path in archive: {0}")]
    UnsafePath(String),
    #[error("archive limit exceeded: {0}")]
    Limit(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("image error: {0}")]
    Image(String),
    #[error("invalid input: {0}")]
    Input(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationOutcome {
    pub project: Project,
    pub from_schema: u32,
    pub migrated: bool,
    pub warnings: Vec<String>,
}

fn max_id_in_value(value: &serde_json::Value, acc: &mut u64) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, item) in map {
                if key == "id" || key == "nextId" {
                    if let Some(number) = item.as_u64() {
                        *acc = (*acc).max(number);
                    }
                }
                max_id_in_value(item, acc);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                max_id_in_value(item, acc);
            }
        }
        _ => {}
    }
}

fn migrate_value(
    mut value: serde_json::Value,
) -> Result<(serde_json::Value, u32, Vec<String>), StoreError> {
    let mut highest = 0_u64;
    max_id_in_value(&value, &mut highest);
    let Some(object) = value.as_object_mut() else {
        return Err(StoreError::Json(
            "project root must be an object".to_string(),
        ));
    };
    let from = object
        .get("schemaVersion")
        .and_then(|value| value.as_u64())
        .unwrap_or(0) as u32;
    if from > CURRENT_SCHEMA_VERSION {
        return Err(StoreError::UnsupportedSchema(from, CURRENT_SCHEMA_VERSION));
    }
    let mut warnings = Vec::new();
    if from < 1 {
        // v0 -> v1: add pixiaVersion, allocate nextId from highest id,
        // fill missing empty tables/fields. Unknown top-level fields are
        // reported as warnings (never silently dropped without a note).
        let known = [
            "schemaVersion",
            "pixiaVersion",
            "name",
            "nextId",
            "scenes",
            "assets",
            "variables",
            "behaviours",
            "animations",
            "stateMachines",
        ];
        let unknown: Vec<String> = object
            .keys()
            .filter(|key| !known.contains(&key.as_str()))
            .cloned()
            .collect();
        for key in unknown {
            warnings.push(format!(
                "legacy field '{key}' from schema 0 was not carried into schema 1"
            ));
        }
        if !object.contains_key("pixiaVersion") {
            object.insert(
                "pixiaVersion".to_string(),
                serde_json::Value::String(env!("CARGO_PKG_VERSION").to_string()),
            );
        }
        let next_id = object
            .get("nextId")
            .and_then(|value| value.as_u64())
            .unwrap_or(0)
            .max(highest + 1)
            .max(1);
        object.insert("nextId".to_string(), serde_json::Value::from(next_id));
        for table in ["scenes", "assets", "variables", "behaviours"] {
            if !object.contains_key(table) {
                object.insert(table.to_string(), serde_json::Value::Array(Vec::new()));
            }
        }
        if !object.contains_key("name") {
            object.insert(
                "name".to_string(),
                serde_json::Value::String("Untitled".to_string()),
            );
            warnings.push("project name was missing; defaulted to Untitled".to_string());
        }
        object.insert("schemaVersion".to_string(), serde_json::Value::from(1));
        warnings.push(format!("migrated project from schema {from} to 1"));
    }
    if from < 2 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        for table in ["animations", "stateMachines"] {
            if !object.contains_key(table) {
                object.insert(table.to_string(), serde_json::Value::Array(Vec::new()));
            }
        }
        object.insert("schemaVersion".to_string(), serde_json::Value::from(2));
        warnings.push(format!("migrated project from schema {} to 2", from.max(1)));
    }
    if from < 3 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 14 adds per-layer render fields (serde defaults) and an
        // optional tile_properties table.
        if !object.contains_key("tileProperties") {
            object.insert(
                "tileProperties".to_string(),
                serde_json::Value::Array(Vec::new()),
            );
        }
        object.insert("schemaVersion".to_string(), serde_json::Value::from(3));
        warnings.push(format!("migrated project from schema {from} to 3"));
    }
    if from < 4 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 16 adds optional audio settings, scene music and sound
        // emitter components (all serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(4));
        warnings.push(format!("migrated project from schema {from} to 4"));
    }
    if from < 5 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 17 adds the optional uiScreens table (serde default).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(5));
        warnings.push(format!("migrated project from schema {from} to 5"));
    }
    if from < 6 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 18 adds variable persistence flags + list values (serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(6));
        warnings.push(format!("migrated project from schema {from} to 6"));
    }
    if from < 7 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 19 adds `gameApiVersion` and optional behaviour scripts
        // (serde defaults: API 1, no script).
        if !object.contains_key("gameApiVersion") {
            object.insert(
                "gameApiVersion".to_string(),
                serde_json::Value::from(pixia_ir::GAME_API_VERSION),
            );
        }
        object.insert("schemaVersion".to_string(), serde_json::Value::from(7));
        warnings.push(format!("migrated project from schema {from} to 7"));
    }
    if from < 8 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 20 adds optional rooms/minimap/y-sort flags and the top-down
        // motor component variant (all serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(8));
        warnings.push(format!("migrated project from schema {from} to 8"));
    }
    if from < 9 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 21 adds optional runner chunks (serde default empty).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(9));
        warnings.push(format!("migrated project from schema {from} to 9"));
    }
    if from < 10 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 22 adds optional GridMotor, puzzle UI actions and the
        // onBlockOnTarget trigger (all serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(10));
        warnings.push(format!("migrated project from schema {from} to 10"));
    }
    if from < 11 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 23 adds optional shooter waves and boss config (serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(11));
        warnings.push(format!("migrated project from schema {from} to 11"));
    }
    if from < 12 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 24 adds platformer depth fields, MovingPlatform/Crumble
        // components and spring/water tile properties (all serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(12));
        warnings.push(format!("migrated project from schema {from} to 12"));
    }
    if from < 13 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 25 adds EnemyAi/BossPattern components, waypoint paths, boss
        // phase stacks and global difficulty (all serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(13));
        warnings.push(format!("migrated project from schema {from} to 13"));
    }
    if from < 14 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 26 adds ParticleEmitter/weather and juice behaviour actions
        // (all serde defaults on existing projects).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(14));
        warnings.push(format!("migrated project from schema {from} to 14"));
    }
    if from < 15 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 27 adds optional dialogues, quests, items and NPC components
        // (all serde defaults on existing projects).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(15));
        warnings.push(format!("migrated project from schema {from} to 15"));
    }
    if from < 16 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 28 adds persistence settings and an optional level map
        // (both serde defaults on existing projects).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(16));
        warnings.push(format!("migrated project from schema {from} to 16"));
    }
    if from < 17 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 33 adds project-local agent memory notes with serde default.
        object.insert("schemaVersion".to_string(), serde_json::Value::from(17));
        warnings.push(format!("migrated project from schema {from} to 17"));
    }
    if from < 18 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 41 adds mobile settings + editable touch controls (serde defaults).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(18));
        warnings.push(format!("migrated project from schema {from} to 18"));
    }
    if from < 19 {
        let object = value
            .as_object_mut()
            .ok_or_else(|| StoreError::Json("project root must be an object".to_string()))?;
        // Stage 45 adds the localization string table (serde default).
        object.insert("schemaVersion".to_string(), serde_json::Value::from(19));
        warnings.push(format!("migrated project from schema {from} to 19"));
    }
    Ok((value, from, warnings))
}

/// Loads raw project JSON, migrates older schemas and validates the IR.
/// Total over malformed input (never panics, never silently drops content).
pub fn load_project_json(raw: &str) -> Result<MigrationOutcome, StoreError> {
    if raw.len() > MAX_PROJECT_JSON_BYTES {
        return Err(StoreError::Limit(format!(
            "project JSON is larger than {} bytes",
            MAX_PROJECT_JSON_BYTES
        )));
    }
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|error| StoreError::Json(error.to_string()))?;
    let (migrated_value, from_schema, warnings) = migrate_value(value)?;
    let project: Project = serde_json::from_value(migrated_value)
        .map_err(|error| StoreError::Json(error.to_string()))?;
    project
        .validate()
        .map_err(|error| StoreError::InvalidProject(error.to_string()))?;
    Ok(MigrationOutcome {
        project,
        from_schema,
        migrated: from_schema < CURRENT_SCHEMA_VERSION,
        warnings,
    })
}

/// Canonical pretty project file text (validated first).
pub fn serialize_project_file(project: &Project) -> Result<String, StoreError> {
    project
        .validate()
        .map_err(|error| StoreError::InvalidProject(error.to_string()))?;
    pixia_ir::serialize_project(project).map_err(|error| StoreError::Json(error.to_string()))
}

/// Deterministic diff summary between two projects for the recovery prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDiff {
    pub scenes: i64,
    pub entities: i64,
    pub behaviours: i64,
    pub variables: i64,
    pub assets: i64,
    pub summary_fa: String,
    pub summary_en: String,
}

pub fn diff_projects(before: &Project, after: &Project) -> ProjectDiff {
    let count_entities = |project: &Project| -> i64 {
        project
            .scenes
            .iter()
            .map(|scene| scene.entities.len() as i64)
            .sum()
    };
    let scenes = after.scenes.len() as i64 - before.scenes.len() as i64;
    let entities = count_entities(after) - count_entities(before);
    let behaviours = after.behaviours.len() as i64 - before.behaviours.len() as i64;
    let variables = after.variables.len() as i64 - before.variables.len() as i64;
    let assets = after.assets.len() as i64 - before.assets.len() as i64;
    let describe = |scenes: i64, entities: i64, behaviours: i64| -> (String, String) {
        let fa_parts: Vec<String> = [
            (scenes, "صحنه"),
            (entities, "موجودیت"),
            (behaviours, "رفتار"),
        ]
        .into_iter()
        .filter(|(delta, _)| *delta != 0)
        .map(|(delta, label)| format!("{label} {:+}", delta))
        .collect();
        let en_parts: Vec<String> = [
            (scenes, "scene"),
            (entities, "entity"),
            (behaviours, "behaviour"),
        ]
        .into_iter()
        .filter(|(delta, _)| *delta != 0)
        .map(|(delta, label)| format!("{label} {:+}", delta))
        .collect();
        (
            if fa_parts.is_empty() {
                "بدون تغییر محسوس".to_string()
            } else {
                fa_parts.join("، ")
            },
            if en_parts.is_empty() {
                "no visible changes".to_string()
            } else {
                en_parts.join(", ")
            },
        )
    };
    let (summary_fa, summary_en) = describe(scenes, entities, behaviours);
    ProjectDiff {
        scenes,
        entities,
        behaviours,
        variables,
        assets,
        summary_fa,
        summary_en,
    }
}

// ---------------- Path sanitisation ----------------

fn sanitize_rel_path(path: &str) -> Result<String, StoreError> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.len() > 200 {
        return Err(StoreError::UnsafePath(path.to_string()));
    }
    if trimmed.contains('\\') || trimmed.contains('\0') {
        return Err(StoreError::UnsafePath(path.to_string()));
    }
    if trimmed.starts_with('/') || trimmed.contains(':') {
        return Err(StoreError::UnsafePath(path.to_string()));
    }
    let mut parts = Vec::new();
    for part in trimmed.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(StoreError::UnsafePath(path.to_string()));
        }
        if part.chars().any(|c| c.is_control()) {
            return Err(StoreError::UnsafePath(path.to_string()));
        }
        parts.push(part);
    }
    Ok(parts.join("/"))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

// ---------------- Incremental atomic folder save/recovery (native fs) ----------------

#[derive(Debug, Clone)]
pub struct StoreFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[cfg(not(target_arch = "wasm32"))]
fn write_atomic_file(target: &std::path::Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| StoreError::Io(error.to_string()))?;
    }
    let tmp = target.with_extension(format!(
        "{}pixia-tmp",
        target
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| format!("{ext}."))
            .unwrap_or_default()
    ));
    {
        use std::io::Write;
        let mut file =
            std::fs::File::create(&tmp).map_err(|error| StoreError::Io(error.to_string()))?;
        file.write_all(bytes)
            .map_err(|error| StoreError::Io(error.to_string()))?;
        file.sync_all()
            .map_err(|error| StoreError::Io(error.to_string()))?;
    }
    std::fs::rename(&tmp, target).map_err(|error| StoreError::Io(error.to_string()))?;
    Ok(())
}

/// Writes project files atomically and incrementally: unchanged files (by
/// sha256) are skipped, changed files are temp+rename, and the previous valid
/// `project.pixia.json` is kept as `.bak` for crash recovery.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_folder_incremental(
    root: &std::path::Path,
    files: &[StoreFile],
) -> Result<Vec<String>, StoreError> {
    std::fs::create_dir_all(root).map_err(|error| StoreError::Io(error.to_string()))?;
    let mut written = Vec::new();
    let mut manifest: BTreeMap<String, String> = BTreeMap::new();
    // Sort so project file is backed up before being replaced.
    let mut ordered: Vec<&StoreFile> = files.iter().collect();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    for file in &ordered {
        let rel = sanitize_rel_path(&file.path)?;
        let target = root.join(&rel);
        let hash = sha256_hex(&file.bytes);
        manifest.insert(rel.clone(), hash.clone());
        let unchanged = std::fs::read(&target)
            .map(|existing| existing == file.bytes)
            .unwrap_or(false);
        if unchanged {
            continue;
        }
        if rel == "project.pixia.json" {
            if let Ok(existing) = std::fs::read(&target) {
                if let Ok(text) = std::str::from_utf8(&existing) {
                    if load_project_json(text).is_ok() {
                        write_atomic_file(&root.join("project.pixia.json.bak"), &existing)?;
                    }
                }
            }
        }
        write_atomic_file(&target, &file.bytes)?;
        written.push(rel);
    }
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| StoreError::Json(error.to_string()))?;
    let manifest_path = root.join(".pixia/save-manifest.json");
    let manifest_unchanged = std::fs::read(&manifest_path)
        .map(|existing| existing == manifest_bytes)
        .unwrap_or(false);
    if !manifest_unchanged {
        write_atomic_file(&manifest_path, &manifest_bytes)?;
    }
    Ok(written)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn build_project_files(
    project: &Project,
    history_json: Option<&str>,
    assets: &BTreeMap<String, Vec<u8>>,
    thumbnail_png: Option<&[u8]>,
) -> Result<Vec<StoreFile>, StoreError> {
    let mut files = vec![StoreFile {
        path: "project.pixia.json".to_string(),
        bytes: serialize_project_file(project)?.into_bytes(),
    }];
    if let Some(history) = history_json {
        files.push(StoreFile {
            path: "history.json".to_string(),
            bytes: history.as_bytes().to_vec(),
        });
    }
    let licences = serde_json::json!({
        "schemaVersion": 1,
        "assets": project.assets.iter().map(|asset| serde_json::json!({
            "id": asset.id,
            "file": asset.path,
            "title": asset.name,
            "licence": asset.licence,
            "sourceUrl": asset.source,
            "sha256": assets.get(&asset.path).map(|bytes| sha256_hex(bytes)),
        })).collect::<Vec<_>>()
    });
    files.push(StoreFile {
        path: "assets/licenses.json".to_string(),
        bytes: serde_json::to_vec_pretty(&licences)
            .map_err(|error| StoreError::Json(error.to_string()))?,
    });
    for (path, bytes) in assets {
        let rel = sanitize_rel_path(path)?;
        files.push(StoreFile {
            path: rel,
            bytes: bytes.clone(),
        });
    }
    if let Some(png) = thumbnail_png {
        files.push(StoreFile {
            path: ".pixia/cache/thumbnail.png".to_string(),
            bytes: png.to_vec(),
        });
    }
    Ok(files)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn make_thumbnail_from_png(png_bytes: &[u8]) -> Result<Vec<u8>, StoreError> {
    if png_bytes.len() > MAX_THUMBNAIL_INPUT_BYTES {
        return Err(StoreError::Limit(
            "thumbnail source image too large".to_string(),
        ));
    }
    pixia_assets::thumbnail_png(png_bytes, 320, 180).map_err(StoreError::Image)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryOutcome {
    pub project: Project,
    pub source: String,
    pub warnings: Vec<String>,
}

/// Opens a project folder; if the primary file is missing/corrupt, recovers
/// from the atomic backup or complete temp file. Never returns invalid IR.
#[cfg(not(target_arch = "wasm32"))]
pub fn recover_folder(root: &std::path::Path) -> Result<RecoveryOutcome, StoreError> {
    let primary = root.join("project.pixia.json");
    let mut warnings = Vec::new();
    let primary_error = match std::fs::read_to_string(&primary) {
        Ok(text) => match load_project_json(&text) {
            Ok(outcome) => {
                warnings.extend(outcome.warnings);
                return Ok(RecoveryOutcome {
                    project: outcome.project,
                    source: "primary".to_string(),
                    warnings,
                });
            }
            Err(error) => Some(error.to_string()),
        },
        Err(error) => Some(error.to_string()),
    };
    if let Some(error) = &primary_error {
        warnings.push(format!("primary project file was unreadable: {error}"));
    }
    for (name, source) in [
        ("project.pixia.json.bak", "backup"),
        ("project.pixia.json.pixia-tmp", "temp"),
        ("project.pixia.json.tmp", "temp"),
    ] {
        let path = root.join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(outcome) = load_project_json(&text) {
                warnings.extend(outcome.warnings);
                warnings.push(format!("recovered from {source} file {name}"));
                return Ok(RecoveryOutcome {
                    project: outcome.project,
                    source: source.to_string(),
                    warnings,
                });
            }
        }
    }
    Err(StoreError::InvalidProject(primary_error.unwrap_or_else(
        || "no valid project file in folder".to_string(),
    )))
}

// ---------------- Deterministic stored zip ----------------

fn write_zip(entries: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, StoreError> {
    if entries.len() > MAX_ZIP_ENTRIES {
        return Err(StoreError::Limit(format!(
            "too many entries ({} > {MAX_ZIP_ENTRIES})",
            entries.len()
        )));
    }
    let mut total = 0usize;
    let mut out = Vec::new();
    let mut central = Vec::new();
    const DOS_TIME: u16 = 0;
    const DOS_DATE: u16 = 0x0021; // 1980-01-01
    for (name, bytes) in entries {
        if bytes.len() > MAX_ZIP_FILE_BYTES {
            return Err(StoreError::Limit(format!("file {name} is too large")));
        }
        total += bytes.len();
        if total > MAX_ZIP_TOTAL_BYTES {
            return Err(StoreError::Limit("archive total size exceeded".to_string()));
        }
        let crc = crc32fast::hash(bytes);
        let offset = out.len() as u32;
        let name_bytes = name.as_bytes();
        if name_bytes.len() > u16::MAX as usize {
            return Err(StoreError::Limit("file name too long".to_string()));
        }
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
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    Ok(out)
}

fn read_u16(data: &[u8], pos: usize) -> Result<u16, StoreError> {
    data.get(pos..pos + 2)
        .map(|slice| u16::from_le_bytes([slice[0], slice[1]]))
        .ok_or_else(|| StoreError::Zip("truncated archive".to_string()))
}

fn read_u32(data: &[u8], pos: usize) -> Result<u32, StoreError> {
    data.get(pos..pos + 4)
        .map(|slice| u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
        .ok_or_else(|| StoreError::Zip("truncated archive".to_string()))
}

/// Parses a deterministic stored zip safely (no deflate, bounded sizes,
/// sanitized paths, CRC checked, duplicate rejected). Malformed input is a
/// typed error, never a panic.
pub fn read_zip(data: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, StoreError> {
    if data.len() > MAX_ZIP_TOTAL_BYTES + 1024 * 1024 {
        return Err(StoreError::Limit("archive is too large".to_string()));
    }
    if data.len() < 22 {
        return Err(StoreError::Zip("archive is truncated".to_string()));
    }
    let search_start = data.len().saturating_sub(65557);
    let mut eocd = None;
    for pos in (search_start..=data.len() - 22).rev() {
        if data[pos..pos + 4] == [0x50, 0x4b, 0x05, 0x06] {
            eocd = Some(pos);
            break;
        }
    }
    let eocd = eocd.ok_or_else(|| StoreError::Zip("missing zip directory".to_string()))?;
    let count = read_u16(data, eocd + 10)? as usize;
    let central_size = read_u32(data, eocd + 12)? as usize;
    let central_offset = read_u32(data, eocd + 16)? as usize;
    if count > MAX_ZIP_ENTRIES {
        return Err(StoreError::Limit(format!("too many entries ({count})")));
    }
    if central_offset
        .checked_add(central_size)
        .map(|end| end > data.len())
        .unwrap_or(true)
    {
        return Err(StoreError::Zip(
            "central directory out of bounds".to_string(),
        ));
    }
    let mut entries = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut pos = central_offset;
    let mut total = 0usize;
    for _ in 0..count {
        if read_u32(data, pos)? != 0x0201_4b50 {
            return Err(StoreError::Zip("bad central directory entry".to_string()));
        }
        let flags = read_u16(data, pos + 8)?;
        let method = read_u16(data, pos + 10)?;
        let crc = read_u32(data, pos + 16)?;
        let compressed = read_u32(data, pos + 20)? as usize;
        let uncompressed = read_u32(data, pos + 24)? as usize;
        let name_len = read_u16(data, pos + 28)? as usize;
        let extra_len = read_u16(data, pos + 30)? as usize;
        let comment_len = read_u16(data, pos + 32)? as usize;
        let local_offset = read_u32(data, pos + 42)? as usize;
        let name_start = pos + 46;
        let name_end = name_start
            .checked_add(name_len)
            .ok_or_else(|| StoreError::Zip("name overflow".to_string()))?;
        let name_bytes = data
            .get(name_start..name_end)
            .ok_or_else(|| StoreError::Zip("truncated entry name".to_string()))?;
        let raw_name = std::str::from_utf8(name_bytes)
            .map_err(|_| StoreError::Zip("file name is not UTF-8".to_string()))?;
        let name = sanitize_rel_path(raw_name)?;
        if flags & 1 != 0 {
            return Err(StoreError::Zip(
                "encrypted archives are not supported".to_string(),
            ));
        }
        if method != 0 {
            return Err(StoreError::Zip(
                "only stored (uncompressed) project zips are supported".to_string(),
            ));
        }
        if compressed != uncompressed {
            return Err(StoreError::Zip("stored entry sizes differ".to_string()));
        }
        if uncompressed > MAX_ZIP_FILE_BYTES {
            return Err(StoreError::Limit(format!("file {name} is too large")));
        }
        total = total
            .checked_add(uncompressed)
            .ok_or_else(|| StoreError::Limit("archive size overflow".to_string()))?;
        if total > MAX_ZIP_TOTAL_BYTES {
            return Err(StoreError::Limit("archive total size exceeded".to_string()));
        }
        if !seen.insert(name.clone()) {
            return Err(StoreError::Zip(format!("duplicate entry {name}")));
        }
        if read_u32(data, local_offset)? != 0x0403_4b50 {
            return Err(StoreError::Zip("bad local header".to_string()));
        }
        let l_name_len = read_u16(data, local_offset + 26)? as usize;
        let l_extra_len = read_u16(data, local_offset + 28)? as usize;
        let data_start = local_offset
            .checked_add(30 + l_name_len + l_extra_len)
            .ok_or_else(|| StoreError::Zip("local header overflow".to_string()))?;
        let data_end = data_start
            .checked_add(compressed)
            .ok_or_else(|| StoreError::Zip("entry overflow".to_string()))?;
        let bytes = data
            .get(data_start..data_end)
            .ok_or_else(|| StoreError::Zip("truncated entry data".to_string()))?
            .to_vec();
        if crc32fast::hash(&bytes) != crc {
            return Err(StoreError::Zip(format!("CRC mismatch for {name}")));
        }
        if name.ends_with('/') {
            return Err(StoreError::Zip(
                "directory entries are not supported".to_string(),
            ));
        }
        entries.insert(name, bytes);
        pos = name_end
            .checked_add(extra_len + comment_len)
            .ok_or_else(|| StoreError::Zip("central entry overflow".to_string()))?;
    }
    Ok(entries)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedProjectZip {
    pub zip: Vec<u8>,
    pub files: Vec<String>,
    pub total_bytes: usize,
}

pub fn export_project_zip(
    project: &Project,
    history_json: Option<&str>,
    assets: &BTreeMap<String, Vec<u8>>,
) -> Result<ExportedProjectZip, StoreError> {
    let mut entries = BTreeMap::new();
    entries.insert(
        "project.pixia.json".to_string(),
        serialize_project_file(project)?.into_bytes(),
    );
    if let Some(history) = history_json {
        entries.insert("history.json".to_string(), history.as_bytes().to_vec());
    }
    let licences = serde_json::json!({
        "schemaVersion": 1,
        "assets": project.assets.iter().map(|asset| serde_json::json!({
            "id": asset.id,
            "file": asset.path,
            "title": asset.name,
            "licence": asset.licence,
            "sourceUrl": asset.source,
            "sha256": assets.get(&asset.path).map(|bytes| sha256_hex(bytes)),
        })).collect::<Vec<_>>()
    });
    entries.insert(
        "assets/licenses.json".to_string(),
        serde_json::to_vec_pretty(&licences)
            .map_err(|error| StoreError::Json(error.to_string()))?,
    );
    let mut seen_hashes = BTreeSet::new();
    for (path, bytes) in assets {
        let rel = sanitize_rel_path(path)?;
        let hash = sha256_hex(bytes);
        if !seen_hashes.insert(hash) {
            // dedupe identical content: keep first path, note by skipping duplicate
            continue;
        }
        entries.insert(rel, bytes.clone());
    }
    let files: Vec<String> = entries.keys().cloned().collect();
    let zip = write_zip(&entries)?;
    let total_bytes = entries.values().map(|bytes| bytes.len()).sum();
    Ok(ExportedProjectZip {
        zip,
        files,
        total_bytes,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedProjectZip {
    pub project: Project,
    pub history_json: Option<String>,
    pub assets: BTreeMap<String, Vec<u8>>,
    pub warnings: Vec<String>,
    pub from_schema: u32,
}

pub fn import_project_zip(zip_bytes: &[u8]) -> Result<ImportedProjectZip, StoreError> {
    let entries = read_zip(zip_bytes)?;
    let project_bytes = entries
        .get("project.pixia.json")
        .ok_or_else(|| StoreError::Zip("project.pixia.json is missing".to_string()))?;
    let project_text = std::str::from_utf8(project_bytes)
        .map_err(|_| StoreError::Zip("project.pixia.json is not UTF-8".to_string()))?;
    let outcome = load_project_json(project_text)?;
    let mut warnings = outcome.warnings;
    let mut assets = BTreeMap::new();
    let mut project_paths = BTreeSet::new();
    for asset in &outcome.project.assets {
        let rel = sanitize_rel_path(&asset.path)?;
        project_paths.insert(rel);
    }
    let mut seen_hashes: BTreeMap<String, String> = BTreeMap::new();
    for (name, bytes) in &entries {
        if name == "project.pixia.json"
            || name == "history.json"
            || name == "assets/licenses.json"
            || name.ends_with('/')
        {
            continue;
        }
        if !project_paths.contains(name) {
            warnings.push(format!("unused file in archive was ignored: {name}"));
            continue;
        }
        let hash = sha256_hex(bytes);
        if let Some(existing) = seen_hashes.get(&hash) {
            if existing != name {
                warnings.push(format!(
                    "duplicate asset content: {name} matches {existing}"
                ));
            }
        } else {
            seen_hashes.insert(hash, name.clone());
        }
        assets.insert(name.clone(), bytes.clone());
    }
    for asset in &outcome.project.assets {
        if !assets.contains_key(&asset.path) {
            warnings.push(format!("asset file missing from archive: {}", asset.path));
        }
    }
    let history_json = entries
        .get("history.json")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(|text| text.to_string());
    Ok(ImportedProjectZip {
        project: outcome.project,
        history_json,
        assets,
        warnings,
        from_schema: outcome.from_schema,
    })
}

pub fn thumbnail_png_base64(png: &[u8], max_w: u32, max_h: u32) -> Result<String, StoreError> {
    if png.len() > MAX_THUMBNAIL_INPUT_BYTES {
        return Err(StoreError::Limit(
            "thumbnail source image too large".to_string(),
        ));
    }
    let thumb = pixia_assets::thumbnail_png(png, max_w, max_h).map_err(StoreError::Image)?;
    Ok(base64::engine::general_purpose::STANDARD.encode(thumb))
}

#[cfg(test)]
mod tests {
    use super::*;

    const V0_FIXTURE: &str = include_str!("../tests/fixtures/project.v0.json");
    const V1_FIXTURE: &str = include_str!("../tests/fixtures/project.v1.json");
    const V2_FIXTURE: &str = include_str!("../tests/fixtures/project.v2.json");

    #[test]
    fn migration_golden_v2_to_v3_keeps_content_and_defaults_layer_fields() {
        let outcome = load_project_json(V2_FIXTURE).unwrap();
        assert_eq!(outcome.from_schema, 2);
        assert!(outcome.migrated);
        assert!(
            outcome
                .warnings
                .iter()
                .any(|line| line.contains("migrated project from schema 2 to 3"))
                && outcome
                    .warnings
                    .iter()
                    .any(|line| line.contains("migrated project from schema 2 to 4"))
        );
        let project = outcome.project;
        assert_eq!(project.schema_version, 19);
        assert_eq!(project.name, "Saved V2");
        assert!(project.tile_properties.is_empty());
        let layer = &project.scenes[0].layers[0];
        assert_eq!(layer.opacity, 1.0);
        assert!(!layer.locked);
        assert_eq!(layer.parallax_x, 1.0);
        assert_eq!(layer.parallax_y, 1.0);
        assert!(matches!(layer.autotile, pixia_ir::AutotileMode::None));
        let saved = serialize_project_file(&project).unwrap();
        let again = load_project_json(&saved).unwrap();
        assert!(!again.migrated);
    }

    #[test]
    fn migration_golden_v1_to_v2_keeps_content_and_adds_animation_tables() {
        let outcome = load_project_json(V1_FIXTURE).unwrap();
        assert_eq!(outcome.from_schema, 1);
        assert!(outcome.migrated);
        assert!(
            outcome
                .warnings
                .iter()
                .any(|line| line.contains("migrated project from schema 1 to 2"))
                && outcome
                    .warnings
                    .iter()
                    .any(|line| line.contains("migrated project from schema 1 to 3"))
                && outcome
                    .warnings
                    .iter()
                    .any(|line| line.contains("migrated project from schema 1 to 4"))
                && outcome
                    .warnings
                    .iter()
                    .any(|line| line.contains("migrated project from schema 1 to 5"))
        );
        let project = outcome.project;
        assert_eq!(project.schema_version, 19);
        assert_eq!(project.name, "Saved V1");
        assert_eq!(project.scenes.len(), 1);
        assert_eq!(project.assets.len(), 1);
        assert!(project.animations.is_empty());
        assert!(project.state_machines.is_empty());
        let saved = serialize_project_file(&project).unwrap();
        let again = load_project_json(&saved).unwrap();
        assert!(!again.migrated);
        assert_eq!(serialize_project_file(&again.project).unwrap(), saved);
    }

    #[test]
    fn migration_golden_v0_to_v1_validates_and_keeps_content() {
        let outcome = load_project_json(V0_FIXTURE).unwrap();
        assert_eq!(outcome.from_schema, 0);
        assert!(outcome.migrated);
        assert!(outcome
            .warnings
            .iter()
            .any(|line| line.contains("migrated")));
        let project = outcome.project;
        assert_eq!(project.name, "Old Demo");
        assert_eq!(project.scenes.len(), 1);
        assert_eq!(project.scenes[0].entities.len(), 1);
        assert_eq!(project.assets.len(), 1);
        assert_eq!(project.next_id, 5, "nextId computed above highest id 4");
        assert_eq!(project.schema_version, 19);
        assert!(project.animations.is_empty());
        assert!(project.state_machines.is_empty());
        assert_eq!(project.scenes[0].layers[0].get_tile(1, 1), 1);
        // Saving the migrated project is deterministic + reloadable.
        let saved = serialize_project_file(&project).unwrap();
        let again = load_project_json(&saved).unwrap();
        assert!(!again.migrated);
        assert_eq!(serialize_project_file(&again.project).unwrap(), saved);
    }

    #[test]
    fn future_schema_and_broken_json_are_typed_errors() {
        let future = r#"{"schemaVersion":99,"name":"Future","nextId":1,"scenes":[],"assets":[],"variables":[],"behaviours":[]}"#;
        assert!(matches!(
            load_project_json(future),
            Err(StoreError::UnsupportedSchema(99, 19))
        ));
        assert!(matches!(
            load_project_json("{not json"),
            Err(StoreError::Json(_))
        ));
        assert!(matches!(load_project_json("[]"), Err(StoreError::Json(_))));
        let mut project = load_project_json(V0_FIXTURE).unwrap().project;
        project.scenes[0].entities[0]
            .components
            .push(pixia_ir::Component::Sprite(pixia_ir::Sprite {
                asset: Some(pixia_ir::Id(999)),
                ..Default::default()
            }));
        let invalid = serde_json::to_string(&project).unwrap();
        assert!(matches!(
            load_project_json(&invalid),
            Err(StoreError::InvalidProject(_))
        ));
    }

    #[test]
    fn diff_projects_summarizes_recovery_changes() {
        let before = load_project_json(V0_FIXTURE).unwrap().project;
        let mut after = before.clone();
        let id = after.allocate_id();
        after.scenes[0]
            .entities
            .push(pixia_ir::Entity::new(id, "New", Default::default()));
        let diff = diff_projects(&before, &after);
        assert_eq!(diff.entities, 1);
        assert!(diff.summary_en.contains("entity +1"));
        assert!(diff.summary_fa.contains("موجودیت"));
    }

    #[test]
    fn zip_round_trip_is_deterministic_and_sanitizes_paths() {
        let project = load_project_json(V0_FIXTURE).unwrap().project;
        let mut assets = BTreeMap::new();
        assets.insert(
            "assets-cc0/kenney-match3/sprites/tiles/tile-kenney.png".to_string(),
            vec![1, 2, 3],
        );
        let a = export_project_zip(&project, Some("{\"history\":[]}"), &assets).unwrap();
        let b = export_project_zip(&project, Some("{\"history\":[]}"), &assets).unwrap();
        assert_eq!(a.zip, b.zip, "same project -> byte-identical zip");
        let imported = import_project_zip(&a.zip).unwrap();
        assert_eq!(
            serialize_project_file(&imported.project).unwrap(),
            serialize_project_file(&project).unwrap()
        );
        assert_eq!(imported.history_json.as_deref(), Some("{\"history\":[]}"));
        assert_eq!(assets, imported.assets);

        let mut unsafe_assets = BTreeMap::new();
        unsafe_assets.insert("../evil.txt".to_string(), vec![9]);
        assert!(matches!(
            export_project_zip(&project, None, &unsafe_assets),
            Err(StoreError::UnsafePath(_))
        ));
    }

    #[test]
    fn zip_with_path_traversal_is_rejected_without_writing() {
        let mut entries = BTreeMap::new();
        entries.insert("../evil.json".to_string(), b"oops".to_vec());
        let zip = write_zip(&entries).unwrap();
        assert!(matches!(read_zip(&zip), Err(StoreError::UnsafePath(_))));
        let mut absolute = BTreeMap::new();
        absolute.insert("/etc/passwd".to_string(), b"x".to_vec());
        let zip = write_zip(&absolute).unwrap();
        assert!(matches!(read_zip(&zip), Err(StoreError::UnsafePath(_))));
        let mut backslash = BTreeMap::new();
        backslash.insert("..\\evil.txt".to_string(), b"x".to_vec());
        let zip = write_zip(&backslash).unwrap();
        assert!(matches!(read_zip(&zip), Err(StoreError::UnsafePath(_))));
    }

    #[test]
    fn zip_limits_and_duplicate_entries_are_rejected() {
        // Too many entries.
        let mut entries = BTreeMap::new();
        for index in 0..(MAX_ZIP_ENTRIES + 1) {
            entries.insert(format!("f{index}.txt"), vec![1]);
        }
        assert!(matches!(write_zip(&entries), Err(StoreError::Limit(_))));
        // Truncated / garbage input never panics.
        assert!(read_zip(b"").is_err());
        assert!(read_zip(b"PK\x05\x06").is_err());
        assert!(read_zip(&[0u8; 4096]).is_err());
    }

    #[test]
    fn thumbnail_base64_downscales_and_caps_size() {
        // Build a small 4x2 PNG.
        let mut pixels = Vec::new();
        for _ in 0..8 {
            pixels.extend_from_slice(&[10, 20, 30, 255]);
        }
        let mut png = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut png, 4, 2);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&pixels).unwrap();
        }
        let b64 = thumbnail_png_base64(&png, 2, 1).unwrap();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        let dec = png::Decoder::new(std::io::Cursor::new(&decoded));
        let mut reader = dec.read_info().unwrap();
        let mut buf = vec![0u8; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (2, 1));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn incremental_folder_save_skips_unchanged_and_recovers_from_backup() {
        let root = std::env::temp_dir().join(format!("pixia-store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project = load_project_json(V0_FIXTURE).unwrap().project;
        let files = build_project_files(&project, Some("{}"), &BTreeMap::new(), None).unwrap();
        let first = save_folder_incremental(&root, &files).unwrap();
        assert!(first.contains(&"project.pixia.json".to_string()));
        let second = save_folder_incremental(&root, &files).unwrap();
        assert!(
            second.is_empty(),
            "unchanged files are not rewritten: {second:?}"
        );
        // Change project, save again: backup keeps previous valid file.
        let mut changed = project.clone();
        changed.name = "Changed Demo".to_string();
        let files2 = build_project_files(&changed, None, &BTreeMap::new(), None).unwrap();
        let third = save_folder_incremental(&root, &files2).unwrap();
        assert!(third.contains(&"project.pixia.json".to_string()));
        assert!(root.join("project.pixia.json.bak").exists());
        // Corrupt primary -> recover from backup (old valid project).
        std::fs::write(root.join("project.pixia.json"), b"{corrupt").unwrap();
        let recovered = recover_folder(&root).unwrap();
        assert_eq!(recovered.source, "backup");
        assert_eq!(recovered.project.name, "Old Demo");
        // Simulate partial temp write left by a crash -> no half file accepted.
        std::fs::write(
            root.join("project.pixia.json.pixia-tmp"),
            b"{\"schemaVersion\":1",
        )
        .unwrap();
        let recovered_again = recover_folder(&root).unwrap();
        assert_eq!(recovered_again.source, "backup");
        let _ = std::fs::remove_dir_all(&root);
    }
}
