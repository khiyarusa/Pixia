//! Export packaging: standalone HTML5 first, desktop and Android later.
//!
//! Contract (docs/04, docs/10, docs/12):
//! - Never export an invalid project; compile + validate first.
//! - Writes are atomic (temp file then rename) and deterministic.
//! - HTML5 folder entry point is always `index.html`.
//!
//! Stage 00 declares the export kinds and entry point; stage 08 writes bundles.

use pixia_compiler::CompileError;
use pixia_ir::Project;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Html5Folder,
    Desktop,
    Android,
}

pub const HTML5_ENTRY: &str = "index.html";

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html5_plan_has_expected_entry() {
        let plan = plan_export(&Project::new("Demo"), ExportKind::Html5Folder).unwrap();
        assert_eq!(plan.entry, "index.html");
    }
}
