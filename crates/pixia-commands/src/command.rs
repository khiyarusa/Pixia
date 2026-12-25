use pixia_ir::{
    Component, ComponentKind, Entity, FieldError, FieldValue, Id, Project, Scene, Transform,
    ValidationError,
};
use serde::{Deserialize, Serialize};

/// Who executed a command. Serialized into the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Actor {
    User,
    Ai,
    System,
}

impl Actor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Ai => "ai",
            Self::System => "system",
        }
    }
}

/// Typed command failure. The UI turns these into friendly messages.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    #[error("scene {0} was not found")]
    SceneNotFound(Id),
    #[error("entity {0} was not found")]
    EntityNotFound(Id),
    #[error("entity {0} already exists")]
    EntityAlreadyExists(Id),
    #[error("component {kind} was not found on entity {entity}")]
    ComponentNotFound { entity: Id, kind: ComponentKind },
    #[error("component {kind} already exists on entity {entity}")]
    ComponentAlreadyExists { entity: Id, kind: ComponentKind },
    #[error("entity {0} cannot lose its Transform component")]
    CannotRemoveTransform(Id),
    #[error("{kind} name must not be empty")]
    EmptyName { kind: &'static str },
    #[error("entity {entity}: {source}")]
    InvalidField {
        entity: Id,
        #[source]
        source: FieldError,
    },
    #[error("project validation failed: {0}")]
    Validation(#[from] ValidationError),
    #[error("transaction must contain at least one command")]
    EmptyTransaction,
    #[error("cannot compute inverse: {0}")]
    InverseUnavailable(String),
}

impl From<FieldError> for CommandError {
    fn from(source: FieldError) -> Self {
        Self::InvalidField {
            entity: Id(0),
            source,
        }
    }
}

/// One entry in the per-Id change stream emitted by the bus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeEvent {
    pub kind: ChangeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_kind: Option<ComponentKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

impl ChangeEvent {
    fn new(kind: ChangeKind) -> Self {
        Self {
            kind,
            scene_id: None,
            entity_id: None,
            component_kind: None,
            field: None,
        }
    }

    fn in_scene(mut self, scene: Id) -> Self {
        self.scene_id = Some(scene);
        self
    }

    fn on_entity(mut self, entity: Id) -> Self {
        self.entity_id = Some(entity);
        self
    }

    fn of_component(mut self, kind: ComponentKind) -> Self {
        self.component_kind = Some(kind);
        self
    }

    fn at_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeKind {
    EntityCreated,
    EntityDeleted,
    EntityMoved,
    EntityRenamed,
    SceneRenamed,
    ComponentAdded,
    ComponentRemoved,
    FieldSet,
}

/// Every mutation of the IR is one of these typed commands.
///
/// Serialized with `type` tags for the typed Tauri bridge and history log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Command {
    CreateEntity {
        scene: Id,
        entity: Entity,
    },
    DeleteEntity {
        scene: Id,
        entity: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    MoveEntity {
        entity: Id,
        x: f32,
        y: f32,
    },
    RenameEntity {
        entity: Id,
        name: String,
    },
    RenameScene {
        scene: Id,
        name: String,
    },
    AddComponent {
        entity: Id,
        component: Component,
    },
    RemoveComponent {
        entity: Id,
        kind: ComponentKind,
    },
    SetComponentField {
        entity: Id,
        kind: ComponentKind,
        field: String,
        value: FieldValue,
    },
}

/// Contract implemented by every IR mutation.
pub trait IrCommand: Sized {
    /// Human-readable labels for history/undo UI.
    fn label_fa(&self) -> String;
    fn label_en(&self) -> String;

    /// Preconditions checked before any mutation.
    fn requires(&self, project: &Project) -> Result<(), CommandError>;

    /// Mutates the project. Must call `requires` first; failure leaves state untouched.
    fn apply(&self, project: &mut Project) -> Result<(), CommandError>;

    /// Produces the command that restores the exact prior state.
    fn inverse(&self, before: &Project, after: &Project) -> Result<Self, CommandError>;

    /// Per-Id change events emitted by this command.
    fn changes(&self, before: &Project, after: &Project) -> Vec<ChangeEvent>;
}

fn locate_entity(project: &Project, id: Id) -> Result<(usize, usize), CommandError> {
    for (scene_idx, scene) in project.scenes.iter().enumerate() {
        for (entity_idx, entity) in scene.entities.iter().enumerate() {
            if entity.id == id {
                return Ok((scene_idx, entity_idx));
            }
        }
    }
    Err(CommandError::EntityNotFound(id))
}

fn entity_ref(project: &Project, id: Id) -> Result<&Entity, CommandError> {
    let (si, ei) = locate_entity(project, id)?;
    Ok(&project.scenes[si].entities[ei])
}

fn entity_mut(project: &mut Project, id: Id) -> Result<&mut Entity, CommandError> {
    let (si, ei) = locate_entity(project, id)?;
    Ok(&mut project.scenes[si].entities[ei])
}

fn scene_idx(project: &Project, id: Id) -> Result<usize, CommandError> {
    project
        .scenes
        .iter()
        .position(|scene| scene.id == id)
        .ok_or(CommandError::SceneNotFound(id))
}

impl Command {
    /// Builds a fresh `CreateEntity` command using the next unused id.
    pub fn create_entity(
        project: &Project,
        scene: Id,
        name: impl Into<String>,
        x: f32,
        y: f32,
    ) -> Self {
        let transform = Transform {
            x,
            y,
            ..Transform::default()
        };
        Self::CreateEntity {
            scene,
            entity: Entity::new(Id(project.next_id), name, transform),
        }
    }

    pub fn move_entity(entity: Id, x: f32, y: f32) -> Self {
        Self::MoveEntity { entity, x, y }
    }

    pub fn set_field(entity: Id, kind: ComponentKind, field: &str, value: FieldValue) -> Self {
        Self::SetComponentField {
            entity,
            kind,
            field: field.to_string(),
            value,
        }
    }

    fn apply_in_place(&self, project: &mut Project) -> Result<(), CommandError> {
        match self {
            Self::CreateEntity { scene, entity } => {
                if entity.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        entity.id,
                    )));
                }
                if locate_entity(project, entity.id).is_ok() {
                    return Err(CommandError::EntityAlreadyExists(entity.id));
                }
                let si = scene_idx(project, *scene)?;
                project.scenes[si].entities.push(entity.clone());
                if entity.id.raw() >= project.next_id {
                    project.next_id = entity.id.raw() + 1;
                }
            }
            Self::DeleteEntity {
                scene,
                entity,
                restore_next_id,
            } => {
                let si = scene_idx(project, *scene)?;
                let before_len = project.scenes[si].entities.len();
                project.scenes[si].entities.retain(|e| e.id != *entity);
                if project.scenes[si].entities.len() == before_len {
                    return Err(CommandError::EntityNotFound(*entity));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::MoveEntity { entity, x, y } => {
                let target = entity_mut(project, *entity)?;
                let transform = target.component_mut(ComponentKind::Transform).ok_or(
                    CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::Transform,
                    },
                )?;
                let Component::Transform(transform) = transform else {
                    unreachable!("ComponentKind::Transform must be a Transform component");
                };
                transform.x = *x;
                transform.y = *y;
            }
            Self::RenameEntity { entity, name } => {
                if name.trim().is_empty() {
                    return Err(CommandError::EmptyName { kind: "entity" });
                }
                entity_mut(project, *entity)?.name = name.trim().to_string();
            }
            Self::RenameScene { scene, name } => {
                if name.trim().is_empty() {
                    return Err(CommandError::EmptyName { kind: "scene" });
                }
                let si = scene_idx(project, *scene)?;
                project.scenes[si].name = name.trim().to_string();
            }
            Self::AddComponent { entity, component } => {
                let target = entity_mut(project, *entity)?;
                let kind = component.kind();
                if target.component(kind).is_some() {
                    return Err(CommandError::ComponentAlreadyExists {
                        entity: *entity,
                        kind,
                    });
                }
                target.components.push(component.clone());
                // Components are a canonically ordered set (deterministic IR bytes).
                target.components.sort_by_key(Component::kind);
            }
            Self::RemoveComponent { entity, kind } => {
                if *kind == ComponentKind::Transform {
                    return Err(CommandError::CannotRemoveTransform(*entity));
                }
                let target = entity_mut(project, *entity)?;
                let before_len = target.components.len();
                target.components.retain(|c| c.kind() != *kind);
                if target.components.len() == before_len {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: *kind,
                    });
                }
            }
            Self::SetComponentField {
                entity,
                kind,
                field,
                value,
            } => {
                let target = entity_mut(project, *entity)?;
                let component =
                    target
                        .component_mut(*kind)
                        .ok_or(CommandError::ComponentNotFound {
                            entity: *entity,
                            kind: *kind,
                        })?;
                component
                    .set_field(field, value)
                    .map_err(|source| CommandError::InvalidField {
                        entity: *entity,
                        source,
                    })?;
            }
        }
        Ok(())
    }
}

impl IrCommand for Command {
    fn label_fa(&self) -> String {
        match self {
            Self::CreateEntity { entity, .. } => format!("ساختن «{}»", entity.name),
            Self::DeleteEntity { .. } => "حذف موجودیت".to_string(),
            Self::MoveEntity { .. } => "جابه‌جایی موجودیت".to_string(),
            Self::RenameEntity { name, .. } => format!("تغییر نام به «{name}»"),
            Self::RenameScene { name, .. } => format!("تغییر نام صحنه به «{name}»"),
            Self::AddComponent { component, .. } => format!("افزودن {}", component.kind()),
            Self::RemoveComponent { kind, .. } => format!("برداشتن {kind}"),
            Self::SetComponentField { field, .. } => format!("تغییر {field}"),
        }
    }

    fn label_en(&self) -> String {
        match self {
            Self::CreateEntity { entity, .. } => format!("Create \"{}\"", entity.name),
            Self::DeleteEntity { .. } => "Delete entity".to_string(),
            Self::MoveEntity { .. } => "Move entity".to_string(),
            Self::RenameEntity { name, .. } => format!("Rename to \"{name}\""),
            Self::RenameScene { name, .. } => format!("Rename scene to \"{name}\""),
            Self::AddComponent { component, .. } => format!("Add {}", component.kind()),
            Self::RemoveComponent { kind, .. } => format!("Remove {kind}"),
            Self::SetComponentField { field, .. } => format!("Set {field}"),
        }
    }

    fn requires(&self, project: &Project) -> Result<(), CommandError> {
        let mut candidate = project.clone();
        self.apply_in_place(&mut candidate)?;
        candidate.validate()?;
        Ok(())
    }

    fn apply(&self, project: &mut Project) -> Result<(), CommandError> {
        self.requires(project)?;
        let mut next = project.clone();
        self.apply_in_place(&mut next)?;
        *project = next;
        Ok(())
    }

    fn inverse(&self, before: &Project, _after: &Project) -> Result<Self, CommandError> {
        match self {
            Self::CreateEntity { scene, entity } => Ok(Self::DeleteEntity {
                scene: *scene,
                entity: entity.id,
                restore_next_id: Some(before.next_id),
            }),
            Self::DeleteEntity { scene, entity, .. } => {
                let si = scene_idx(before, *scene)?;
                let snapshot = before.scenes[si]
                    .entities
                    .iter()
                    .find(|e| e.id == *entity)
                    .cloned()
                    .ok_or(CommandError::EntityNotFound(*entity))?;
                Ok(Self::CreateEntity {
                    scene: *scene,
                    entity: snapshot,
                })
            }
            Self::MoveEntity { entity, .. } => {
                let transform = entity_ref(before, *entity)?
                    .component(ComponentKind::Transform)
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::Transform,
                    })?;
                let Component::Transform(transform) = transform else {
                    unreachable!("ComponentKind::Transform must be a Transform component");
                };
                Ok(Self::MoveEntity {
                    entity: *entity,
                    x: transform.x,
                    y: transform.y,
                })
            }
            Self::RenameEntity { entity, .. } => Ok(Self::RenameEntity {
                entity: *entity,
                name: entity_ref(before, *entity)?.name.clone(),
            }),
            Self::RenameScene { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::RenameScene {
                    scene: *scene,
                    name: before.scenes[si].name.clone(),
                })
            }
            Self::AddComponent { entity, component } => Ok(Self::RemoveComponent {
                entity: *entity,
                kind: component.kind(),
            }),
            Self::RemoveComponent { entity, kind } => {
                let snapshot = entity_ref(before, *entity)?
                    .component(*kind)
                    .cloned()
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: *kind,
                    })?;
                Ok(Self::AddComponent {
                    entity: *entity,
                    component: snapshot,
                })
            }
            Self::SetComponentField {
                entity,
                kind,
                field,
                ..
            } => {
                let old = entity_ref(before, *entity)?
                    .component(*kind)
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: *kind,
                    })?
                    .get_field(field)
                    .map_err(|source| CommandError::InvalidField {
                        entity: *entity,
                        source,
                    })?;
                Ok(Self::SetComponentField {
                    entity: *entity,
                    kind: *kind,
                    field: field.clone(),
                    value: old,
                })
            }
        }
    }

    fn changes(&self, _before: &Project, after: &Project) -> Vec<ChangeEvent> {
        let scene_of = |entity: Id| {
            locate_entity(after, entity)
                .ok()
                .map(|(si, _)| after.scenes[si].id)
        };
        match self {
            Self::CreateEntity { scene, entity } => {
                vec![ChangeEvent::new(ChangeKind::EntityCreated)
                    .in_scene(*scene)
                    .on_entity(entity.id)]
            }
            Self::DeleteEntity { scene, entity, .. } => {
                vec![ChangeEvent::new(ChangeKind::EntityDeleted)
                    .in_scene(*scene)
                    .on_entity(*entity)]
            }
            Self::MoveEntity { entity, .. } => {
                let mut ev = ChangeEvent::new(ChangeKind::EntityMoved).on_entity(*entity);
                if let Some(scene) = scene_of(*entity) {
                    ev = ev.in_scene(scene);
                }
                vec![ev]
            }
            Self::RenameEntity { entity, .. } => {
                let mut ev = ChangeEvent::new(ChangeKind::EntityRenamed).on_entity(*entity);
                if let Some(scene) = scene_of(*entity) {
                    ev = ev.in_scene(scene);
                }
                vec![ev]
            }
            Self::RenameScene { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneRenamed).in_scene(*scene)]
            }
            Self::AddComponent { entity, component } => {
                let mut ev = ChangeEvent::new(ChangeKind::ComponentAdded)
                    .on_entity(*entity)
                    .of_component(component.kind());
                if let Some(scene) = scene_of(*entity) {
                    ev = ev.in_scene(scene);
                }
                vec![ev]
            }
            Self::RemoveComponent { entity, kind } => {
                let mut ev = ChangeEvent::new(ChangeKind::ComponentRemoved)
                    .on_entity(*entity)
                    .of_component(*kind);
                if let Some(scene) = scene_of(*entity) {
                    ev = ev.in_scene(scene);
                }
                vec![ev]
            }
            Self::SetComponentField {
                entity,
                kind,
                field,
                ..
            } => {
                let mut ev = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .of_component(*kind)
                    .at_field(field.clone());
                if let Some(scene) = scene_of(*entity) {
                    ev = ev.in_scene(scene);
                }
                vec![ev]
            }
        }
    }
}

/// Re-export convenience: a scene builder used by tests and bridge defaults.
pub fn new_scene_with_id(id: Id, name: impl Into<String>) -> Scene {
    Scene::new(id, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::{serialize_project, Asset, AssetKind, Transform, Variable, VariableValue};

    fn base_project() -> Project {
        let mut project = Project::new("Demo");
        let scene_id = project.allocate_id();
        let entity_id = project.allocate_id();
        let asset_id = project.allocate_id();
        let var_id = project.allocate_id();
        project.assets.push(Asset {
            id: asset_id,
            name: "Hero".into(),
            kind: AssetKind::Sprite,
            path: "assets/hero.png".into(),
            source: "original".into(),
            licence: "CC0-1.0".into(),
        });
        project.variables.push(Variable::global(
            var_id,
            "coins",
            VariableValue::Number(0.0),
        ));
        let mut scene = Scene::new(scene_id, "Level 1");
        let mut hero = Entity::new(entity_id, "Hero", Transform::default());
        hero.components
            .push(Component::Collectible(Default::default()));
        scene.entities.push(hero);
        project.scenes.push(scene);
        project
    }

    #[test]
    fn apply_and_inverse_restore_byte_identical_project() {
        let before = base_project();
        let before_bytes = serialize_project(&before).unwrap();
        let scene = before.scenes[0].id;
        let entity = before.scenes[0].entities[0].id;
        let command = Command::move_entity(entity, 120.0, -30.5);
        let mut after = before.clone();
        command.apply(&mut after).unwrap();
        assert_ne!(serialize_project(&after).unwrap(), before_bytes);
        let inverse = command.inverse(&before, &after).unwrap();
        let mut restored = after.clone();
        inverse.apply(&mut restored).unwrap();
        assert_eq!(serialize_project(&restored).unwrap(), before_bytes);
        // Creation undo restores next_id as well.
        let create = Command::create_entity(&before, scene, "Coin", 10.0, 20.0);
        let mut created = before.clone();
        create.apply(&mut created).unwrap();
        let undo = create.inverse(&before, &created).unwrap();
        let mut restored = created;
        undo.apply(&mut restored).unwrap();
        assert_eq!(serialize_project(&restored).unwrap(), before_bytes);
    }

    #[test]
    fn failed_command_leaves_project_untouched() {
        let project = base_project();
        let bytes = serialize_project(&project).unwrap();
        let mut target = project.clone();
        let bad = Command::MoveEntity {
            entity: project.scenes[0].entities[0].id,
            x: f32::NAN,
            y: 0.0,
        };
        assert!(bad.apply(&mut target).is_err());
        assert_eq!(serialize_project(&target).unwrap(), bytes);
    }

    #[test]
    fn remove_transform_is_rejected() {
        let project = base_project();
        let entity = project.scenes[0].entities[0].id;
        let cmd = Command::RemoveComponent {
            entity,
            kind: ComponentKind::Transform,
        };
        assert_eq!(
            cmd.requires(&project),
            Err(CommandError::CannotRemoveTransform(entity))
        );
    }
}
