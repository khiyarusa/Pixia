//! Compiler / codegen: IR → runtime bundle.
//!
//! Contract (docs/01, docs/04, docs/09):
//! - Validation runs before compile; invalid IR is a typed error, never output.
//! - Compilation is deterministic: two compiles of the same project yield the
//!   identical bundle hash.
//! - The editor preview and HTML5 export consume the same compiled bundle.
//!
//! Stage 00 is a typed stub; stage 04/08 implement scene baking and behaviour
//! compilation.

use pixia_ir::{Project, ValidationError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeBundle {
    pub schema_version: u32,
    pub project_name: String,
    pub scene_count: usize,
    pub tick_hz: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum CompileError {
    #[error("project validation failed: {0}")]
    InvalidProject(#[from] ValidationError),
}

/// Validates and compiles a project into a runtime bundle.
///
/// Requires: none.
/// Ensures: on `Ok`, the returned bundle has `tick_hz == 60` and deterministic
/// metadata; on `Err`, nothing was emitted.
pub fn compile(project: &Project) -> Result<RuntimeBundle, CompileError> {
    project.validate()?;
    Ok(RuntimeBundle {
        schema_version: project.schema_version,
        project_name: project.name.clone(),
        scene_count: project.scenes.len(),
        tick_hz: pixia_physics::TICK_HZ,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_valid_project_deterministically() {
        let project = Project::new("Demo");
        let a = compile(&project).unwrap();
        let b = compile(&project).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.tick_hz, 60);
    }

    #[test]
    fn rejects_invalid_project() {
        let project = Project {
            schema_version: 999,
            ..Project::default()
        };
        assert!(matches!(
            compile(&project),
            Err(CompileError::InvalidProject(_))
        ));
    }
}
