//! Tauri 2 desktop shell for Pixia.
//!
//! Contract (docs/01, docs/11):
//! - The shell owns OS integration only (window, keyring, dialogs, updater).
//! - Bridge messages are typed and versioned; heavy work lives in Rust core crates.
//! - No secrets in the repository; the AI key is stored in the OS keyring.

use pixia_commands::{apply_batch, Actor, ApplyResponse, BridgeInfo, Command, CommandError};
use pixia_ir::Project;
use serde::{Deserialize, Serialize};

/// Typed error DTO for the bridge; mirrors `BridgeErrorDto` in `src/lib/bridge.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeError {
    pub code: String,
    pub message: String,
}

impl From<CommandError> for BridgeError {
    fn from(error: CommandError) -> Self {
        let code = match &error {
            CommandError::SceneNotFound(_) => "sceneNotFound",
            CommandError::EntityNotFound(_) => "entityNotFound",
            CommandError::EntityAlreadyExists(_) => "entityAlreadyExists",
            CommandError::ComponentNotFound { .. } => "componentNotFound",
            CommandError::ComponentAlreadyExists { .. } => "componentAlreadyExists",
            CommandError::CannotRemoveTransform(_) => "cannotRemoveTransform",
            CommandError::EmptyName { .. } => "emptyName",
            CommandError::InvalidField { .. } => "invalidField",
            CommandError::Validation(_) => "validation",
            CommandError::EmptyTransaction => "emptyTransaction",
            CommandError::InverseUnavailable(_) => "inverseUnavailable",
        };
        Self {
            code: code.to_string(),
            message: error.to_string(),
        }
    }
}

/// Typed bridge probe: versioned schema constants shared with the UI.
#[tauri::command]
fn schema_version() -> u32 {
    pixia_ir::SCHEMA_VERSION
}

#[tauri::command]
fn bridge_info() -> BridgeInfo {
    BridgeInfo::current()
}

/// Creates a validated empty project.
#[tauri::command]
fn new_project(name: String) -> Result<Project, BridgeError> {
    let project = Project::new(name);
    project
        .validate()
        .map_err(|error| BridgeError::from(CommandError::Validation(error)))?;
    Ok(project)
}

/// Applies a batch of typed commands atomically through the Command Bus.
#[tauri::command]
fn apply_commands(
    project: Project,
    actor: Actor,
    commands: Vec<Command>,
) -> Result<ApplyResponse, BridgeError> {
    apply_batch(&project, actor, commands).map_err(BridgeError::from)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            schema_version,
            bridge_info,
            new_project,
            apply_commands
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
        assert_eq!(schema_version(), 1);
        let info = bridge_info();
        assert_eq!(info.ir_schema_version, 1);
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
}
