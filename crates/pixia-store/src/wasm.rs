//! Browser WASM surface for the project store (stage 10): migration,
//! canonical serialization, project zip export/import, thumbnails.
use std::collections::BTreeMap;

use base64::Engine as _;
use pixia_ir::Project;
use serde::{Deserialize, Serialize};

use crate::{
    diff_projects, export_project_zip, import_project_zip, load_project_json,
    serialize_project_file, thumbnail_png_base64, ProjectDiff, StoreError,
};

#[no_mangle]
pub extern "C" fn pixia_store_alloc(len: usize) -> *mut u8 {
    let boxed = vec![0_u8; len].into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

fn encode<T: Serialize>(value: &T) -> *mut u8 {
    let payload = serde_json::to_string(value).unwrap_or_else(|error| {
        format!(
            "{{\"ok\":false,\"error\":\"{}\"}}",
            error.to_string().replace('"', "'")
        )
    });
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

fn error_response(error: StoreError) -> StoreResponse {
    StoreResponse {
        ok: false,
        error: Some(error.to_string()),
        ..StoreResponse::default()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreResponse {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assets: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub from_schema: u32,
    #[serde(default)]
    pub migrated: bool,
    #[serde(default)]
    pub total_bytes: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub png_base64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff: Option<ProjectDiff>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SerializeRequest {
    project: Project,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ZipExportRequest {
    project: Project,
    #[serde(default)]
    history_json: Option<String>,
    #[serde(default)]
    assets: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ZipImportRequest {
    zip_base64: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThumbnailRequest {
    png_base64: String,
    max_width: u32,
    max_height: u32,
}

fn b64() -> base64::engine::general_purpose::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

/// Loads/migrates/validates raw project JSON.
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_migrate(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box) {
        Ok(text) => match load_project_json(text) {
            Ok(outcome) => StoreResponse {
                ok: true,
                project_json: serde_json::to_string(&outcome.project).ok(),
                warnings: outcome.warnings,
                from_schema: outcome.from_schema,
                migrated: outcome.migrated,
                ..StoreResponse::default()
            },
            Err(error) => error_response(error),
        },
        Err(_) => error_response(StoreError::Json("project JSON is not UTF-8".to_string())),
    };
    encode(&response)
}

/// Canonical pretty project file text.
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_serialize(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<SerializeRequest>(text).ok())
    {
        Some(request) => match serialize_project_file(&request.project) {
            Ok(file) => StoreResponse {
                ok: true,
                project_file: Some(file),
                ..StoreResponse::default()
            },
            Err(error) => error_response(error),
        },
        None => error_response(StoreError::Input("invalid serialize request".to_string())),
    };
    encode(&response)
}

/// Exports a deterministic project zip.
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_export_zip(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<ZipExportRequest>(text).ok())
    {
        Some(request) => {
            let mut assets = BTreeMap::new();
            let mut decode_error = None;
            for (path, encoded) in &request.assets {
                match b64().decode(encoded.as_bytes()) {
                    Ok(bytes) => {
                        assets.insert(path.clone(), bytes);
                    }
                    Err(error) => {
                        decode_error = Some(format!("invalid base64 for {path}: {error}"));
                        break;
                    }
                }
            }
            match decode_error {
                Some(message) => error_response(StoreError::Input(message)),
                None => match export_project_zip(
                    &request.project,
                    request.history_json.as_deref(),
                    &assets,
                ) {
                    Ok(exported) => StoreResponse {
                        ok: true,
                        zip_base64: Some(b64().encode(&exported.zip)),
                        files: exported.files,
                        total_bytes: exported.total_bytes,
                        ..StoreResponse::default()
                    },
                    Err(error) => error_response(error),
                },
            }
        }
        None => error_response(StoreError::Input("invalid zip export request".to_string())),
    };
    encode(&response)
}

/// Imports a project zip (stored method only, sanitized paths + caps).
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_import_zip(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<ZipImportRequest>(text).ok())
    {
        Some(request) => match b64().decode(request.zip_base64.as_bytes()) {
            Ok(zip) => match import_project_zip(&zip) {
                Ok(imported) => StoreResponse {
                    ok: true,
                    project_json: serde_json::to_string(&imported.project).ok(),
                    history_json: imported.history_json,
                    assets: imported
                        .assets
                        .into_iter()
                        .map(|(path, bytes)| (path, b64().encode(bytes)))
                        .collect(),
                    warnings: imported.warnings,
                    from_schema: imported.from_schema,
                    ..StoreResponse::default()
                },
                Err(error) => error_response(error),
            },
            Err(error) => error_response(StoreError::Input(format!("invalid zip base64: {error}"))),
        },
        None => error_response(StoreError::Input("invalid zip import request".to_string())),
    };
    encode(&response)
}

/// Rust thumbnail resize (nearest neighbour) for recent-project cards.
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_thumbnail(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<ThumbnailRequest>(text).ok())
    {
        Some(request) => match b64().decode(request.png_base64.as_bytes()) {
            Ok(png) => match thumbnail_png_base64(&png, request.max_width, request.max_height) {
                Ok(encoded) => StoreResponse {
                    ok: true,
                    png_base64: Some(encoded),
                    ..StoreResponse::default()
                },
                Err(error) => error_response(error),
            },
            Err(error) => error_response(StoreError::Input(format!("invalid png base64: {error}"))),
        },
        None => error_response(StoreError::Input("invalid thumbnail request".to_string())),
    };
    encode(&response)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiffRequest {
    before_project_json: String,
    after_project_json: String,
}

/// Diff summary between two project files (recovery prompt).
///
/// # Safety
/// `ptr` must come from `pixia_store_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_store_diff(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<DiffRequest>(text).ok())
    {
        Some(request) => match (
            load_project_json(&request.before_project_json),
            load_project_json(&request.after_project_json),
        ) {
            (Ok(before), Ok(after)) => StoreResponse {
                ok: true,
                diff: Some(diff_projects(&before.project, &after.project)),
                ..StoreResponse::default()
            },
            (Err(error), _) | (_, Err(error)) => error_response(error),
        },
        None => error_response(StoreError::Input("invalid diff request".to_string())),
    };
    encode(&response)
}
