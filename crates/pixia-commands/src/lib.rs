//! Pixia Command Bus — every edit, visual or AI, is a typed command.
//!
//! Contract (docs/01, docs/09, docs/14):
//! - Every command declares `requires`, `ensures`, an `inverse`, and fa/en labels.
//! - Validation runs before commit; a failed command leaves the IR untouched.
//! - Apply-then-undo restores a byte-identical IR (property-tested).
//! - Commands apply inside transactions; one gesture/plan = one Undo step.
//! - History is bounded (default 200) and persisted as `history.json`.

mod bus;
mod command;
pub mod format_import;
mod history;
mod session;
mod template;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use bus::CommandBus;
pub use command::{new_scene_with_id, ChangeEvent, ChangeKind, Command, CommandError, IrCommand};
pub use history::{
    History, HistoryError, LogEntry, Transaction, DEFAULT_HISTORY_LIMIT, HISTORY_SCHEMA_VERSION,
};
pub use session::{
    apply_in_session, handle_core_request, starter_project, CommandSession, CoreRequest,
    CoreResponse, SessionSnapshot, SESSION_SCHEMA_VERSION,
};
pub use template::{
    arena_template, arena_template_session, platformer_template, platformer_template_session,
    puzzle_template, puzzle_template_session, runner_template, runner_template_session,
    shooter_template, shooter_template_session, topdown_template, topdown_template_session,
};

/// Re-exported actor identity for logs and history (shared with the AI agent).
pub use command::Actor;

/// Typed Tauri bridge payloads (versioned schema constant lives in `pixia-ir`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeInfo {
    pub bridge_version: u32,
    pub ir_schema_version: u32,
    pub history_schema_version: u32,
    pub default_history_limit: usize,
}

impl BridgeInfo {
    pub fn current() -> Self {
        Self {
            bridge_version: pixia_ir::BRIDGE_SCHEMA_VERSION,
            ir_schema_version: pixia_ir::SCHEMA_VERSION,
            history_schema_version: HISTORY_SCHEMA_VERSION,
            default_history_limit: DEFAULT_HISTORY_LIMIT,
        }
    }
}

/// Result of applying a batch of commands through the typed bridge.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResponse {
    pub project: pixia_ir::Project,
    pub transaction: Transaction,
    pub undo_depth: usize,
    pub redo_depth: usize,
}

/// Typed error DTO shared by Tauri and WASM bridges (mirrors TS `BridgeErrorDto`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeErrorInfo {
    pub code: String,
    pub message: String,
}

impl BridgeErrorInfo {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn no_session() -> Self {
        Self::new("noSession", "no project is open in the core session")
    }
}

impl From<CommandError> for BridgeErrorInfo {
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
            CommandError::LayerNotFound { .. } => "layerNotFound",
            CommandError::EmptyTileCells => "emptyTileCells",
            CommandError::TileOutOfBounds { .. } => "tileOutOfBounds",
            CommandError::NoChange => "noChange",
            CommandError::BehaviourNotFound(_) => "behaviourNotFound",
            CommandError::BehaviourAlreadyExists(_) => "behaviourAlreadyExists",
            CommandError::AnimationNotFound(_) => "animationNotFound",
            CommandError::AnimationAlreadyExists(_) => "animationAlreadyExists",
            CommandError::StateMachineNotFound(_) => "stateMachineNotFound",
            CommandError::StateMachineAlreadyExists(_) => "stateMachineAlreadyExists",
            CommandError::UiScreenNotFound(_) => "uiScreenNotFound",
            CommandError::UiScreenAlreadyExists(_) => "uiScreenAlreadyExists",
            CommandError::VariableNotFound(_) => "variableNotFound",
            CommandError::DialogueNotFound(_) => "dialogueNotFound",
            CommandError::DialogueAlreadyExists(_) => "dialogueAlreadyExists",
            CommandError::QuestNotFound(_) => "questNotFound",
            CommandError::QuestAlreadyExists(_) => "questAlreadyExists",
            CommandError::ItemNotFound(_) => "itemNotFound",
            CommandError::ItemAlreadyExists(_) => "itemAlreadyExists",
        };
        Self {
            code: code.to_string(),
            message: error.to_string(),
        }
    }
}

/// Applies one command batch to a project without carrying UI history state.
/// Used by the Tauri bridge; validation failures return typed `CommandError`.
pub fn apply_batch(
    project: &pixia_ir::Project,
    actor: Actor,
    commands: Vec<Command>,
) -> Result<ApplyResponse, CommandError> {
    let mut bus = CommandBus::new(project.clone()).map_err(CommandError::Validation)?;
    let transaction = bus.execute(actor, commands)?;
    Ok(ApplyResponse {
        project: bus.project().clone(),
        transaction,
        undo_depth: bus.history().undo_depth(),
        redo_depth: bus.history().redo_depth(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::{Id, Project};

    #[test]
    fn missing_scene_is_a_typed_error() {
        let project = Project::default();
        let command = Command::CreateEntity {
            scene: Id(42),
            entity: pixia_ir::Entity::new(Id(1), "X", Default::default()),
        };
        assert_eq!(
            command.requires(&project),
            Err(CommandError::SceneNotFound(Id(42)))
        );
    }

    #[test]
    fn bridge_info_is_versioned() {
        let info = BridgeInfo::current();
        assert_eq!(info.bridge_version, pixia_ir::BRIDGE_SCHEMA_VERSION);
        assert_eq!(info.ir_schema_version, pixia_ir::SCHEMA_VERSION);
    }

    #[test]
    fn new_scene_helper_builds_scene() {
        let scene = new_scene_with_id(Id(1), "Test");
        assert_eq!(scene.name, "Test");
    }
}
