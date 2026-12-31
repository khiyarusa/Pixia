//! Stateful editor session + typed core protocol shared by the Tauri shell and
//! the browser-preview WASM build. All mutations still ride the Command Bus.
use pixia_ir::{
    Asset, AssetKind, Component, Entity, Id, Project, Scene, Sprite, TileLayer, TileLayerKind,
    Transform, ValidationError, Variable, VariableValue,
};
use serde::{Deserialize, Serialize};

use crate::bus::CommandBus;
use crate::command::{Actor, ChangeEvent, Command, CommandError};
use crate::history::Transaction;
use crate::{BridgeErrorInfo, BridgeInfo, HistoryError};

pub const SESSION_SCHEMA_VERSION: u32 = 1;

/// Read-only projection returned to the UI after every command/undo/redo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    pub schema_version: u32,
    pub project: Project,
    pub undo_depth: usize,
    pub redo_depth: usize,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_label_fa: Option<String>,
    pub undo_label_en: Option<String>,
    pub redo_label_fa: Option<String>,
    pub redo_label_en: Option<String>,
    pub events: Vec<ChangeEvent>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub conditions: Vec<pixia_ir::ConditionCatalogueEntry>,
    #[serde(default)]
    pub blob47_table: Vec<u16>,
}

/// Owns one live Command Bus session (project + bounded history).
pub struct CommandSession {
    bus: CommandBus,
}

impl CommandSession {
    pub fn new(project: Project) -> Result<Self, ValidationError> {
        Ok(Self {
            bus: CommandBus::new(project)?,
        })
    }

    pub fn from_bus(bus: CommandBus) -> Self {
        Self { bus }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let history = self.bus.history();
        SessionSnapshot {
            schema_version: SESSION_SCHEMA_VERSION,
            project: self.bus.project().clone(),
            undo_depth: history.undo_depth(),
            redo_depth: history.redo_depth(),
            can_undo: history.can_undo(),
            can_redo: history.can_redo(),
            undo_label_fa: history
                .next_undo()
                .map(|transaction| transaction.label_fa.clone()),
            undo_label_en: history
                .next_undo()
                .map(|transaction| transaction.label_en.clone()),
            redo_label_fa: history
                .next_redo()
                .map(|transaction| transaction.label_fa.clone()),
            redo_label_en: history
                .next_redo()
                .map(|transaction| transaction.label_en.clone()),
            events: Vec::new(),
            warnings: {
                let mut warnings = pixia_ir::animation_warnings(self.bus.project());
                warnings.extend(pixia_ir::dialogue_warnings(self.bus.project()));
                warnings.extend(pixia_physics::puzzle_warnings(self.bus.project()));
                warnings
            },
            conditions: pixia_ir::condition_catalogue(),
            blob47_table: pixia_ir::blob47_table(),
        }
    }

    pub fn apply(
        &mut self,
        actor: Actor,
        label_fa: Option<String>,
        label_en: Option<String>,
        commands: Vec<Command>,
    ) -> Result<SessionSnapshot, CommandError> {
        let transaction = match (label_fa, label_en) {
            (Some(fa), Some(en)) => self.bus.execute_named(actor, fa, en, commands)?,
            _ => self.bus.execute(actor, commands)?,
        };
        Ok(self.with_events(&transaction))
    }

    pub fn undo(&mut self) -> Result<SessionSnapshot, CommandError> {
        match self.bus.undo()? {
            Some(transaction) => Ok(self.with_events(&transaction)),
            None => Ok(self.snapshot()),
        }
    }

    pub fn redo(&mut self) -> Result<SessionSnapshot, CommandError> {
        match self.bus.redo()? {
            Some(transaction) => Ok(self.with_events(&transaction)),
            None => Ok(self.snapshot()),
        }
    }

    pub fn history_json(&self) -> Result<String, HistoryError> {
        self.bus.history_json()
    }

    pub fn restore_history_json(&mut self, json: &str) -> Result<(), HistoryError> {
        self.bus.restore_history_json(json)
    }

    pub fn bus(&self) -> &CommandBus {
        &self.bus
    }

    /// Places a sprite entity with a Rust-allocated fresh Id (one transaction).
    pub fn place_entity(
        &mut self,
        scene: Id,
        name: String,
        asset_id: Id,
        x: f32,
        y: f32,
        scale: f32,
    ) -> CoreResponse {
        let entity_id = Id(self.bus.project().next_id);
        let label_fa = format!("گذاشتن «{name}»");
        let label_en = format!("Place \"{name}\"");
        let transform = Transform {
            x,
            y,
            scale_x: scale,
            scale_y: scale,
            ..Transform::default()
        };
        let mut entity = Entity::new(entity_id, name, transform);
        entity.components.push(Component::Sprite(Sprite {
            asset: Some(asset_id),
            ..Sprite::default()
        }));
        let command = Command::CreateEntity { scene, entity };
        match self.apply(Actor::User, Some(label_fa), Some(label_en), vec![command]) {
            Ok(snapshot) => CoreResponse::snapshot(snapshot),
            Err(error) => CoreResponse::error(error.into()),
        }
    }

    fn with_events(&self, transaction: &Transaction) -> SessionSnapshot {
        let mut snapshot = self.snapshot();
        snapshot.events = transaction.events.clone();
        snapshot
    }
}

/// Builds the default editable project: one scene, three tile layers, and the
/// vendored CC0 Kenney sprites recorded with source + licence (docs/06).
///
/// Requires: none. Ensures: returned project passes `validate()` when `name` is
/// non-empty; ids are allocated by Rust and never reused.
pub fn starter_project(name: impl Into<String>) -> Project {
    const CC0_SOURCE: &str = "https://github.com/KenneyNL/Starter-Kit-Match-3";
    const CC0_LICENCE: &str = "CC0-1.0";

    let mut project = Project::new(name);
    let scene_id = project.allocate_id();
    let ground_id = project.allocate_id();
    let decoration_id = project.allocate_id();
    let collision_id = project.allocate_id();

    let assets = [
        (
            "Hero",
            "assets-cc0/kenney-match3/sprites/tiles/tile-kenney.png",
        ),
        (
            "Grass Tile",
            "assets-cc0/kenney-match3/sprites/tiles/tile-grass.png",
        ),
        (
            "Spike Tile",
            "assets-cc0/kenney-match3/sprites/tiles/tile-spikes.png",
        ),
        (
            "Gem Tile",
            "assets-cc0/kenney-match3/sprites/tiles/tile-gem.png",
        ),
        (
            "Sparkle",
            "assets-cc0/kenney-match3/sprites/particles/sparkle.png",
        ),
    ];
    for (asset_name, path) in assets {
        let id = project.allocate_id();
        project.assets.push(Asset {
            id,
            name: asset_name.to_string(),
            kind: AssetKind::Sprite,
            path: path.to_string(),
            source: CC0_SOURCE.to_string(),
            licence: CC0_LICENCE.to_string(),
            frames: 1,
        });
    }

    let coins_id = project.allocate_id();
    project.variables.push(Variable::global(
        coins_id,
        "coins",
        VariableValue::Number(0.0),
    ));

    let mut scene = Scene::new(scene_id, "Level 1");
    scene
        .layers
        .push(TileLayer::new(ground_id, "Ground", TileLayerKind::Ground));
    scene.layers.push(TileLayer::new(
        decoration_id,
        "Decoration",
        TileLayerKind::Decoration,
    ));
    scene.layers.push(TileLayer::new(
        collision_id,
        "Collision",
        TileLayerKind::Collision,
    ));
    project.scenes.push(scene);
    project
}

/// Typed request sent from the UI to either Tauri or the WASM core.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "method",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CoreRequest {
    BridgeInfo,
    NewProject {
        name: String,
    },
    /// Builds a complete sample template through the Command Bus
    /// (`template = "topdown"` for the top-down adventure, default platformer).
    NewTemplateProject {
        name: String,
        #[serde(default)]
        template: Option<String>,
    },
    /// Stage 48: import Tiled/LDtk/Godot map data into a fresh project.
    ImportFormat {
        format: String,
        content: String,
    },
    UseProject {
        project: Project,
    },
    Snapshot,
    ApplyCommands {
        actor: Actor,
        commands: Vec<Command>,
        label_fa: Option<String>,
        label_en: Option<String>,
    },
    Undo,
    Redo,
    HistoryJson,
    /// Places a sprite entity; the Rust core allocates the fresh Id.
    PlaceEntity {
        scene: Id,
        name: String,
        asset_id: Id,
        x: f32,
        y: f32,
        scale: f32,
    },
}

/// Typed response from the core protocol (both WASM and Tauri use the same shapes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SessionSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge_info: Option<BridgeInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_report: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<BridgeErrorInfo>,
}

impl CoreResponse {
    pub fn error(error: BridgeErrorInfo) -> Self {
        Self {
            ok: false,
            snapshot: None,
            bridge_info: None,
            history_json: None,
            import_report: None,
            error: Some(error),
        }
    }

    fn snapshot(snapshot: SessionSnapshot) -> Self {
        Self {
            ok: true,
            snapshot: Some(snapshot),
            bridge_info: None,
            history_json: None,
            import_report: None,
            error: None,
        }
    }
}

/// Dispatches one typed request against the mutable session (empty = no project yet).
pub fn handle_core_request(
    session: &mut Option<CommandSession>,
    request: CoreRequest,
) -> CoreResponse {
    match request {
        CoreRequest::BridgeInfo => CoreResponse {
            ok: true,
            snapshot: None,
            bridge_info: Some(BridgeInfo::current()),
            history_json: None,
            import_report: None,
            error: None,
        },
        CoreRequest::NewProject { name } => {
            let project = starter_project(name);
            match CommandSession::new(project) {
                Ok(new_session) => {
                    let snapshot = new_session.snapshot();
                    *session = Some(new_session);
                    CoreResponse::snapshot(snapshot)
                }
                Err(error) => CoreResponse::error(error.into()),
            }
        }
        CoreRequest::NewTemplateProject { name, template } => {
            let result = match template.as_deref() {
                Some("topdown") => crate::template::topdown_template_session(name),
                Some("runner") => crate::template::runner_template_session(name),
                Some("puzzle") => crate::template::puzzle_template_session(name),
                Some("shooter") => crate::template::shooter_template_session(name),
                Some("arena") => crate::template::arena_template_session(name),
                _ => crate::template::platformer_template_session(name),
            };
            match result {
                Ok(new_session) => {
                    let snapshot = new_session.snapshot();
                    *session = Some(new_session);
                    CoreResponse::snapshot(snapshot)
                }
                Err(error) => CoreResponse::error(error.into()),
            }
        }
        CoreRequest::ImportFormat { format, content } => {
            match crate::format_import::parse_map(&format, &content) {
                Ok(parsed) => {
                    let mut bus = match CommandBus::new(starter_project("Imported Map")) {
                        Ok(bus) => bus,
                        Err(error) => return CoreResponse::error(error.into()),
                    };
                    let scene_id = bus.project().scenes[0].id;
                    let ground_layer = bus.project().scenes[0].layers[0].id;
                    let mut commands: Vec<Command> = vec![
                        Command::RenameScene {
                            scene: scene_id,
                            name: format!("{} Import", parsed.format),
                        },
                        Command::ResizeScene {
                            scene: scene_id,
                            width: (parsed.width_tiles * parsed.tile_size).clamp(320, 16000),
                            height: (parsed.height_tiles * parsed.tile_size).clamp(240, 16000),
                        },
                    ];
                    if !parsed.tiles.is_empty() {
                        commands.push(Command::PaintTiles {
                            scene: scene_id,
                            layer: ground_layer,
                            cells: parsed
                                .tiles
                                .iter()
                                .take(60_000)
                                .map(|(x, y, tile)| pixia_ir::TileCell {
                                    x: *x,
                                    y: *y,
                                    tile: *tile,
                                })
                                .collect(),
                        });
                    }
                    let first_id = bus.project().next_id;
                    for (next_id, object) in (first_id..).zip(parsed.objects.iter().take(500)) {
                        let id = pixia_ir::Id(next_id);
                        let mut entity = pixia_ir::Entity::new(
                            id,
                            &object.name,
                            pixia_ir::Transform {
                                x: object.x,
                                y: object.y,
                                ..pixia_ir::Transform::default()
                            },
                        );
                        entity.components.push(Component::Body(pixia_ir::Body {
                            kind: pixia_ir::BodyKind::Static,
                            width: object.width.max(8.0),
                            height: object.height.max(8.0),
                            ..pixia_ir::Body::default()
                        }));
                        entity.components.push(Component::Tag(pixia_ir::Tag {
                            tags: vec![object.kind.clone()],
                        }));
                        entity.components.sort_by_key(|component| component.kind());
                        commands.push(Command::CreateEntity {
                            scene: scene_id,
                            entity,
                        });
                    }
                    if let Err(error) = bus.execute_named(
                        Actor::System,
                        "ورود نقشهٔ بیرونی",
                        "Import external map",
                        commands,
                    ) {
                        return CoreResponse::error(error.into());
                    }
                    let project = bus.project().clone();
                    match CommandSession::new(project) {
                        Ok(new_session) => {
                            let snapshot = new_session.snapshot();
                            *session = Some(new_session);
                            CoreResponse {
                                ok: true,
                                snapshot: Some(snapshot),
                                bridge_info: None,
                                history_json: None,
                                import_report: Some(serde_json::json!(parsed)),
                                error: None,
                            }
                        }
                        Err(error) => CoreResponse::error(error.into()),
                    }
                }
                Err(message) => CoreResponse::error(BridgeErrorInfo::new("import", message)),
            }
        }
        CoreRequest::UseProject { project } => match CommandSession::new(project) {
            Ok(new_session) => {
                let snapshot = new_session.snapshot();
                *session = Some(new_session);
                CoreResponse::snapshot(snapshot)
            }
            Err(error) => CoreResponse::error(error.into()),
        },
        CoreRequest::Snapshot => match session {
            Some(active) => CoreResponse::snapshot(active.snapshot()),
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
        CoreRequest::ApplyCommands {
            actor,
            commands,
            label_fa,
            label_en,
        } => match session {
            Some(active) => match active.apply(actor, label_fa, label_en, commands) {
                Ok(snapshot) => CoreResponse::snapshot(snapshot),
                Err(error) => CoreResponse::error(error.into()),
            },
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
        CoreRequest::Undo => match session {
            Some(active) => match active.undo() {
                Ok(snapshot) => CoreResponse::snapshot(snapshot),
                Err(error) => CoreResponse::error(error.into()),
            },
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
        CoreRequest::Redo => match session {
            Some(active) => match active.redo() {
                Ok(snapshot) => CoreResponse::snapshot(snapshot),
                Err(error) => CoreResponse::error(error.into()),
            },
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
        CoreRequest::HistoryJson => match session {
            Some(active) => match active.history_json() {
                Ok(json) => CoreResponse {
                    ok: true,
                    snapshot: None,
                    bridge_info: None,
                    history_json: Some(json),
                    import_report: None,
                    error: None,
                },
                Err(error) => CoreResponse::error(error.into()),
            },
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
        CoreRequest::PlaceEntity {
            scene,
            name,
            asset_id,
            x,
            y,
            scale,
        } => match session {
            Some(active) => active.place_entity(scene, name, asset_id, x, y, scale),
            None => CoreResponse::error(BridgeErrorInfo::no_session()),
        },
    }
}

/// Helper for the Tauri shell: apply batch through a fresh session (stage 01 API).
pub fn apply_in_session(
    session: &mut Option<CommandSession>,
    request: CoreRequest,
) -> CoreResponse {
    handle_core_request(session, request)
}

impl From<ValidationError> for BridgeErrorInfo {
    fn from(error: ValidationError) -> Self {
        Self {
            code: "validation".to_string(),
            message: error.to_string(),
        }
    }
}

impl From<HistoryError> for BridgeErrorInfo {
    fn from(error: HistoryError) -> Self {
        Self {
            code: "history".to_string(),
            message: error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::Id;

    #[test]
    fn starter_project_is_valid_and_has_three_layers_and_cc0_assets() {
        let project = starter_project("Demo");
        project.validate().unwrap();
        assert_eq!(project.scenes.len(), 1);
        assert_eq!(project.scenes[0].layers.len(), 3);
        assert_eq!(project.assets.len(), 5);
        assert!(project
            .assets
            .iter()
            .all(|asset| asset.licence == "CC0-1.0" && !asset.source.is_empty()));
    }

    #[test]
    fn core_dispatch_applies_undoes_and_redoes_tiles_and_entities() {
        let mut session: Option<CommandSession> = None;
        let info = handle_core_request(&mut session, CoreRequest::BridgeInfo);
        assert!(info.ok);
        assert!(info.bridge_info.is_some());

        let created = handle_core_request(
            &mut session,
            CoreRequest::NewProject {
                name: "Demo".into(),
            },
        );
        assert!(created.ok);
        let project = created.snapshot.unwrap().project;
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let hero = project.assets[0].id;
        let initial = pixia_ir::serialize_project(&project).unwrap();

        let applied = handle_core_request(
            &mut session,
            CoreRequest::ApplyCommands {
                actor: Actor::User,
                commands: vec![
                    Command::PaintTiles {
                        scene,
                        layer,
                        cells: vec![
                            pixia_ir::TileCell {
                                x: 1,
                                y: 1,
                                tile: 1,
                            },
                            pixia_ir::TileCell {
                                x: 2,
                                y: 1,
                                tile: 1,
                            },
                        ],
                    },
                    Command::CreateEntity {
                        scene,
                        entity: {
                            let mut e = pixia_ir::Entity::new(
                                Id(project.next_id),
                                "Hero",
                                pixia_ir::Transform::default(),
                            );
                            e.components
                                .push(pixia_ir::Component::Sprite(pixia_ir::Sprite {
                                    asset: Some(hero),
                                    ..Default::default()
                                }));
                            e
                        },
                    },
                ],
                label_fa: Some("تست".into()),
                label_en: Some("Test".into()),
            },
        );
        assert!(applied.ok, "apply failed: {:?}", applied.error);
        let snap = applied.snapshot.unwrap();
        assert_eq!(snap.undo_depth, 1);
        assert!(snap.can_undo);
        assert_eq!(snap.project.scenes[0].layers[0].get_tile(1, 1), 1);

        let undone = handle_core_request(&mut session, CoreRequest::Undo);
        assert!(undone.ok);
        let snap = undone.snapshot.unwrap();
        assert_eq!(pixia_ir::serialize_project(&snap.project).unwrap(), initial);
        assert!(snap.can_redo);

        let redone = handle_core_request(&mut session, CoreRequest::Redo);
        assert!(redone.ok);
        assert_eq!(redone.snapshot.unwrap().project.scenes[0].entities.len(), 1);
    }

    #[test]
    fn core_dispatch_places_entity_with_rust_allocated_id() {
        let mut session: Option<CommandSession> = None;
        let created = handle_core_request(
            &mut session,
            CoreRequest::NewProject {
                name: "Demo".into(),
            },
        );
        let project = created.snapshot.unwrap().project;
        let scene = project.scenes[0].id;
        let hero = project.assets[0].id;
        let placed = handle_core_request(
            &mut session,
            CoreRequest::PlaceEntity {
                scene,
                name: "Hero".into(),
                asset_id: hero,
                x: 224.0,
                y: 192.0,
                scale: 0.25,
            },
        );
        assert!(placed.ok, "place failed: {:?}", placed.error);
        let snap = placed.snapshot.unwrap();
        assert_eq!(snap.project.scenes[0].entities.len(), 1);
        assert_eq!(snap.events[0].kind, crate::ChangeKind::EntityCreated);
    }

    #[test]
    fn core_dispatch_reports_typed_errors_without_state_change() {
        let mut session: Option<CommandSession> = None;
        let no_session = handle_core_request(&mut session, CoreRequest::Undo);
        assert!(!no_session.ok);
        assert_eq!(no_session.error.unwrap().code, "noSession");

        let bad = handle_core_request(&mut session, CoreRequest::NewProject { name: "  ".into() });
        assert!(!bad.ok);
        assert_eq!(bad.error.unwrap().code, "validation");
    }
}
