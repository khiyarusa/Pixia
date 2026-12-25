//! Pixia Command Bus — every edit, visual or AI, is a typed command.
//!
//! Contract (docs/01, docs/09, docs/14):
//! - Every command declares `requires`, `ensures`, an `inverse`, and fa/en labels.
//! - Validation runs before apply; a failed command leaves the IR untouched.
//! - Apply-then-inverse restores a byte-identical IR (property test in stage 01).
//! - Commands apply inside transactions; one gesture/plan = one Undo step.
//!
//! Stage 00 defines the typed contract; stage 01 implements the bus, history
//! and concrete commands.

use pixia_ir::{Id, Project};

/// Typed command failure. The UI turns these into friendly messages.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    #[error("scene {0} was not found")]
    SceneNotFound(Id),
    #[error("command is not implemented in this stage: {0}")]
    Unsupported(&'static str),
}

/// Contract implemented by every IR mutation.
///
/// Requires: `requires` succeeds and `apply` receives a validated project.
/// Ensures: after `apply`, the project is valid and its change is exactly the
/// inverse of `inverse()`.
pub trait IrCommand {
    type Inverse;

    /// Human-readable labels for history/undo UI.
    fn label_fa(&self) -> String;
    fn label_en(&self) -> String;

    /// Preconditions checked before any mutation.
    fn requires(&self, project: &Project) -> Result<(), CommandError>;

    /// Mutates the project. Must call `requires` first.
    fn apply(&self, project: &mut Project) -> Result<(), CommandError>;

    /// Produces the command that restores the exact prior state.
    fn inverse(&self) -> Self::Inverse;
}

/// Placeholder lookup used by stage 00 smoke tests and reused in stage 01.
pub fn scene_index(project: &Project, id: Id) -> Result<usize, CommandError> {
    project
        .scenes
        .iter()
        .position(|scene| scene.id == id)
        .ok_or(CommandError::SceneNotFound(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_scene_is_a_typed_error() {
        let project = Project::default();
        assert_eq!(
            scene_index(&project, Id(42)),
            Err(CommandError::SceneNotFound(Id(42)))
        );
    }
}
