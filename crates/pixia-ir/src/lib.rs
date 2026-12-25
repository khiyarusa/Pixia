//! Pixia IR — the single typed, versioned source of truth for a project.
//!
//! Contract (docs/01, docs/03, docs/09):
//! - All mutation happens through the Command Bus; views never edit IR in place.
//! - Every node has a stable [`Id`] allocated by Rust; names are display data.
//! - Serialization is deterministic: same project ⇒ byte-identical JSON.
//! - Validation returns typed errors, never panics, and never mutates input.
//!
//! Stage 00 keeps the minimal spine needed by the workspace skeleton; stage 01
//! grows the full scene/entity/component model and migrations.

use serde::{Deserialize, Serialize};

/// Version of the serialized project schema. Bump with every schema change.
pub const SCHEMA_VERSION: u32 = 1;

/// Stable identity within one project. Never reused, allocated by Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

impl Id {
    pub const fn raw(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Typed IR validation errors. User data must never cause a panic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("unsupported schema version {found} (expected {expected})")]
    UnsupportedSchema { found: u32, expected: u32 },
    #[error("project name must not be empty")]
    EmptyProjectName,
    #[error("duplicate scene id {0}")]
    DuplicateSceneId(Id),
    #[error("next_id {next_id} must be greater than every allocated id ({max_id})")]
    NextIdTooSmall { next_id: u64, max_id: u64 },
}

/// Minimal project root. Stage 01 expands scenes → layers → entities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub schema_version: u32,
    pub name: String,
    pub next_id: u64,
    pub scenes: Vec<Scene>,
}

impl Default for Project {
    fn default() -> Self {
        Self::new("Untitled")
    }
}

impl Project {
    /// Creates a valid empty project with the current schema version.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            name: name.into(),
            next_id: 1,
            scenes: Vec::new(),
        }
    }

    /// Allocates a fresh id. Callers must use this instead of hand-writing ids.
    pub fn allocate_id(&mut self) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        id
    }

    /// Validates referential integrity and invariants.
    ///
    /// Requires: none.
    /// Ensures: `Ok(())` iff the project is safe to compile or export.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ValidationError::UnsupportedSchema {
                found: self.schema_version,
                expected: SCHEMA_VERSION,
            });
        }
        if self.name.trim().is_empty() {
            return Err(ValidationError::EmptyProjectName);
        }

        let mut seen = std::collections::BTreeSet::new();
        let mut max_id = 0_u64;
        for scene in &self.scenes {
            if !seen.insert(scene.id) {
                return Err(ValidationError::DuplicateSceneId(scene.id));
            }
            max_id = max_id.max(scene.id.raw());
        }
        if self.next_id <= max_id {
            return Err(ValidationError::NextIdTooSmall {
                next_id: self.next_id,
                max_id,
            });
        }
        Ok(())
    }
}

/// Minimal scene node. Stage 01 adds layers, entities and components.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub id: Id,
    pub name: String,
}

/// Serializes a project deterministically (canonical key order, trailing newline).
///
/// Requires: `project.validate()` is `Ok`.
/// Ensures: parsing the output yields an equal project, and serializing the
/// same project twice yields identical bytes.
pub fn serialize_project(project: &Project) -> Result<String, ValidationError> {
    project.validate()?;
    let mut out = serde_json::to_string(project).map_err(|_| ValidationError::EmptyProjectName)?;
    out.push('\n');
    Ok(out)
}

/// Parses and validates a project file.
///
/// Ensures: returned project satisfies IR invariants.
pub fn deserialize_project(json: &str) -> Result<Project, ProjectParseError> {
    let project: Project = serde_json::from_str(json)?;
    project.validate()?;
    Ok(project)
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectParseError {
    #[error("invalid project JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid project: {0}")]
    Validation(#[from] ValidationError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_project_is_valid_and_round_trips_deterministically() {
        let mut project = Project::new("Sample");
        let id = project.allocate_id();
        project.scenes.push(Scene {
            id,
            name: "Level 1".into(),
        });
        project.validate().unwrap();

        let first = serialize_project(&project).unwrap();
        let second = serialize_project(&project).unwrap();
        assert_eq!(first, second);
        assert_eq!(deserialize_project(&first).unwrap(), project);
    }

    #[test]
    fn validation_reports_duplicate_ids_without_panicking() {
        let mut project = Project::new("Bad");
        let id = Id(1);
        project.scenes.push(Scene {
            id,
            name: "A".into(),
        });
        project.scenes.push(Scene {
            id,
            name: "B".into(),
        });
        project.next_id = 2;
        assert_eq!(
            project.validate(),
            Err(ValidationError::DuplicateSceneId(id))
        );
    }

    #[test]
    fn validation_rejects_schema_mismatch() {
        let project = Project {
            schema_version: SCHEMA_VERSION + 1,
            ..Project::new("Future")
        };
        assert!(matches!(
            project.validate(),
            Err(ValidationError::UnsupportedSchema { .. })
        ));
    }
}
