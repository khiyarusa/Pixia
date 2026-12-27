//! Tauri 2 desktop shell for Pixia.
//!
//! Contract (docs/01, docs/11):
//! - The shell owns OS integration only (window, keyring, dialogs, updater).
//! - Bridge messages are typed and versioned; heavy work lives in Rust core crates.
//! - No secrets in the repository; the AI key is stored in the OS keyring.

use std::sync::Mutex;

use pixia_commands::{
    apply_batch, handle_core_request, Actor, ApplyResponse, BridgeErrorInfo, BridgeInfo, Command,
    CommandSession, CoreRequest, CoreResponse,
};
use pixia_ir::Project;
use tauri::State;

/// Desktop core session state (project + bounded history).
#[derive(Default)]
pub struct CoreState(pub Mutex<Option<CommandSession>>);

type BridgeError = BridgeErrorInfo;

/// Typed bridge probe: versioned schema constants shared with the UI.
#[tauri::command]
fn schema_version() -> u32 {
    pixia_ir::SCHEMA_VERSION
}

#[tauri::command]
fn bridge_info() -> BridgeInfo {
    BridgeInfo::current()
}

/// Creates a validated starter project (one scene, three layers, CC0 assets).
#[tauri::command]
fn new_project(name: String) -> Result<Project, BridgeError> {
    let project = pixia_commands::starter_project(name);
    project
        .validate()
        .map_err(|error| BridgeError::from(pixia_commands::CommandError::Validation(error)))?;
    Ok(project)
}

/// Stage 01 stateless batch command (kept for contract tests).
#[tauri::command]
fn apply_commands(
    project: Project,
    actor: Actor,
    commands: Vec<Command>,
) -> Result<ApplyResponse, BridgeError> {
    apply_batch(&project, actor, commands).map_err(BridgeError::from)
}

/// Unified typed core protocol used by the editor (also served by the WASM core).
#[tauri::command]
fn core_call(request: CoreRequest, state: State<'_, CoreState>) -> CoreResponse {
    let mut guard = match state.0.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    handle_core_request(&mut guard, request)
}

const KEYRING_SERVICE: &str = "Pixia";

fn keyring_entry(provider: &str) -> Result<keyring::Entry, String> {
    let provider = provider.trim();
    if provider.is_empty()
        || provider.len() > 64
        || !provider
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("provider id must be 1-64 letters, digits, '-' or '_'".to_string());
    }
    keyring::Entry::new(KEYRING_SERVICE, provider).map_err(|error| error.to_string())
}

/// Saves the user's own AI provider key in the OS keyring (never a file).
#[tauri::command]
fn ai_key_save(provider: String, key: String) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("API key must not be empty".to_string());
    }
    keyring_entry(&provider)?
        .set_password(key)
        .map_err(|error| error.to_string())
}

/// Loads the AI provider key from the OS keyring; empty string when unset.
#[tauri::command]
fn ai_key_get(provider: String) -> Result<Option<String>, String> {
    match keyring_entry(&provider)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Removes the AI provider key from the OS keyring.
#[tauri::command]
fn ai_key_delete(provider: String) -> Result<(), String> {
    match keyring_entry(&provider)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(CoreState::default())
        .invoke_handler(tauri::generate_handler![
            schema_version,
            bridge_info,
            new_project,
            apply_commands,
            core_call,
            ai_key_save,
            ai_key_get,
            ai_key_delete
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pixia");
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::Scene;

    #[test]
    fn bridge_versions_are_reported() {
        assert_eq!(schema_version(), pixia_ir::SCHEMA_VERSION);
        let info = bridge_info();
        assert_eq!(info.ir_schema_version, pixia_ir::SCHEMA_VERSION);
        assert_eq!(info.bridge_version, pixia_ir::BRIDGE_SCHEMA_VERSION);
    }

    #[test]
    fn bridge_applies_typed_commands_and_returns_events() {
        let mut project = Project::new("Bridge Demo");
        let scene_id = project.allocate_id();
        project.scenes.push(Scene::new(scene_id, "Level 1"));
        let command = Command::create_entity(&project, scene_id, "Hero", 12.0, 34.0);
        let response = apply_commands(project, Actor::User, vec![command]).unwrap();
        assert_eq!(response.project.scenes[0].entities.len(), 1);
        assert_eq!(response.transaction.events.len(), 1);
        assert_eq!(response.undo_depth, 1);
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["transaction"]["events"][0]["kind"], "entityCreated");
    }

    #[test]
    fn bridge_errors_are_typed_and_stable() {
        let project = Project::new("Bridge Demo");
        let error = apply_commands(project, Actor::User, vec![]).unwrap_err();
        assert_eq!(error.code, "emptyTransaction");
        let error = new_project("   ".into()).unwrap_err();
        assert_eq!(error.code, "validation");
    }

    #[test]
    fn keyring_provider_ids_are_sanitized_and_keys_never_serialized() {
        assert!(keyring_entry("").is_err());
        assert!(keyring_entry("bad provider!").is_err());
        assert!(keyring_entry(&"a".repeat(65)).is_err());
        assert!(ai_key_save("valid-provider".into(), "   ".into()).is_err());
    }

    #[test]
    fn core_protocol_creates_starter_project_and_applies_tiles() {
        let mut session: Option<CommandSession> = None;
        let created = handle_core_request(
            &mut session,
            CoreRequest::NewProject {
                name: "Desktop".into(),
            },
        );
        assert!(created.ok);
        let project = created.snapshot.unwrap().project;
        assert_eq!(project.scenes[0].layers.len(), 3);
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let applied = handle_core_request(
            &mut session,
            CoreRequest::ApplyCommands {
                actor: Actor::User,
                commands: vec![Command::PaintTiles {
                    scene,
                    layer,
                    cells: vec![pixia_ir::TileCell {
                        x: 2,
                        y: 2,
                        tile: 1,
                    }],
                }],
                label_fa: Some("نقاشی".into()),
                label_en: Some("Paint".into()),
            },
        );
        assert!(applied.ok);
        assert_eq!(
            applied.snapshot.unwrap().project.scenes[0].layers[0].get_tile(2, 2),
            1
        );
    }
}
