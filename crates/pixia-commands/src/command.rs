use pixia_ir::{
    AiWaypoint, Animation, AudioSettings, AutotileMode, Behaviour, BehaviourCard, BehaviourScript,
    BossPhase, CameraSettings, Component, ComponentKind, Dialogue, EnemyAi, Entity, FieldError,
    FieldValue, Id, ItemDef, LevelMap, LocaleEntry, MobileSettings, Npc, ParticleEmitter,
    PersistenceSettings, Project, Quest, Scene, StateMachine, TileCell, TileLayer, TileProperties,
    TilePropertiesEntry, TouchControl, Transform, UiScreen, ValidationError, Variable,
    WeatherSettings,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
    #[error("scene {scene} has no layer {layer}")]
    LayerNotFound { scene: Id, layer: Id },
    #[error("tile command must include at least one cell")]
    EmptyTileCells,
    #[error("tile ({x}, {y}) is outside the scene bounds")]
    TileOutOfBounds { x: u32, y: u32 },
    #[error("command would not change anything")]
    NoChange,
    #[error("behaviour {0} was not found")]
    BehaviourNotFound(Id),
    #[error("behaviour {0} already exists")]
    BehaviourAlreadyExists(Id),
    #[error("animation {0} was not found")]
    AnimationNotFound(Id),
    #[error("animation {0} already exists")]
    AnimationAlreadyExists(Id),
    #[error("state machine {0} was not found")]
    StateMachineNotFound(Id),
    #[error("state machine {0} already exists")]
    StateMachineAlreadyExists(Id),
    #[error("variable {0} was not found")]
    VariableNotFound(Id),
    #[error("UI screen {0} was not found")]
    UiScreenNotFound(Id),
    #[error("UI screen {0} already exists")]
    UiScreenAlreadyExists(Id),
    #[error("dialogue {0} was not found")]
    DialogueNotFound(Id),
    #[error("dialogue {0} already exists")]
    DialogueAlreadyExists(Id),
    #[error("quest {0} was not found")]
    QuestNotFound(Id),
    #[error("quest {0} already exists")]
    QuestAlreadyExists(Id),
    #[error("item {0} was not found")]
    ItemNotFound(Id),
    #[error("item {0} already exists")]
    ItemAlreadyExists(Id),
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behaviour_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tiles: Vec<TileCell>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_machine_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_screen_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variable_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialogue_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest_id: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<Id>,
}

impl ChangeEvent {
    fn new(kind: ChangeKind) -> Self {
        Self {
            kind,
            scene_id: None,
            entity_id: None,
            component_kind: None,
            field: None,
            layer_id: None,
            behaviour_id: None,
            tiles: Vec::new(),
            animation_id: None,
            state_machine_id: None,
            ui_screen_id: None,
            variable_id: None,
            dialogue_id: None,
            quest_id: None,
            item_id: None,
        }
    }

    fn in_layer(mut self, layer: Id) -> Self {
        self.layer_id = Some(layer);
        self
    }

    fn with_tiles(mut self, tiles: Vec<TileCell>) -> Self {
        self.tiles = tiles;
        self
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

    fn on_behaviour(mut self, behaviour: Id) -> Self {
        self.behaviour_id = Some(behaviour);
        self
    }

    fn on_animation(mut self, animation: Id) -> Self {
        self.animation_id = Some(animation);
        self
    }

    fn on_state_machine(mut self, machine: Id) -> Self {
        self.state_machine_id = Some(machine);
        self
    }

    fn on_ui_screen(mut self, screen: Id) -> Self {
        self.ui_screen_id = Some(screen);
        self
    }

    fn on_variable(mut self, variable: Id) -> Self {
        self.variable_id = Some(variable);
        self
    }

    fn on_dialogue(mut self, dialogue: Id) -> Self {
        self.dialogue_id = Some(dialogue);
        self
    }

    fn on_quest(mut self, quest: Id) -> Self {
        self.quest_id = Some(quest);
        self
    }

    fn on_item(mut self, item: Id) -> Self {
        self.item_id = Some(item);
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
    TilesPainted,
    BehaviourAttached,
    BehaviourDetached,
    BehaviourEdited,
    BehaviourScriptChanged,
    AssetAdded,
    AssetRemoved,
    SceneCreated,
    SceneDeleted,
    LayerAdded,
    LayerRemoved,
    SceneResized,
    SceneBackgroundSet,
    AnimationAdded,
    AnimationRemoved,
    AnimationUpdated,
    StateMachineAdded,
    StateMachineRemoved,
    StateMachineUpdated,
    LayerSettingsUpdated,
    TilePropertiesUpdated,
    SceneCameraUpdated,
    AudioSettingsUpdated,
    SceneMusicUpdated,
    UiScreenAdded,
    UiScreenRemoved,
    UiScreenUpdated,
    VariableAdded,
    VariableUpdated,
    VariableRemoved,
    DialogueAdded,
    DialogueRemoved,
    DialogueUpdated,
    QuestAdded,
    QuestRemoved,
    QuestUpdated,
    ItemAdded,
    ItemRemoved,
    ItemUpdated,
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
    PaintTiles {
        scene: Id,
        layer: Id,
        cells: Vec<TileCell>,
    },
    FillTiles {
        scene: Id,
        layer: Id,
        start_x: u32,
        start_y: u32,
        tile: u16,
    },
    AttachBehaviour {
        behaviour: Behaviour,
    },
    DetachBehaviour {
        behaviour: Behaviour,
    },
    EditBehaviourGraph {
        behaviour: Id,
        cards: Vec<BehaviourCard>,
    },
    /// Sets or clears (None) the optional direct-code script on a behaviour.
    SetBehaviourScript {
        behaviour: Id,
        script: Option<BehaviourScript>,
    },
    AddAsset {
        asset: pixia_ir::Asset,
    },
    RemoveAsset {
        asset: pixia_ir::Asset,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    CreateScene {
        scene: Scene,
    },
    DeleteScene {
        scene: Scene,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    AddLayer {
        scene: Id,
        layer: pixia_ir::TileLayer,
    },
    RemoveLayer {
        scene: Id,
        layer: pixia_ir::TileLayer,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    ResizeScene {
        scene: Id,
        width: u32,
        height: u32,
    },
    SetSceneBackground {
        scene: Id,
        background: Option<String>,
    },
    AddAnimation {
        animation: Animation,
    },
    RemoveAnimation {
        animation: Animation,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetAnimation {
        animation: Animation,
    },
    AddStateMachine {
        machine: StateMachine,
    },
    RemoveStateMachine {
        machine: StateMachine,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetStateMachine {
        machine: StateMachine,
    },
    SetLayerSettings {
        scene: Id,
        layer: Id,
        opacity: f32,
        locked: bool,
        parallax_x: f32,
        parallax_y: f32,
        autotile: AutotileMode,
    },
    SetTileProperties {
        tile: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        properties: Option<TileProperties>,
    },
    SetSceneCamera {
        scene: Id,
        camera: CameraSettings,
    },
    SetAudioSettings {
        settings: AudioSettings,
    },
    SetSceneMusic {
        scene: Id,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        music: Option<Id>,
    },
    /// Replaces the whole procedural runner chunk table (stage 21). Validation
    /// (geometry + id uniqueness) runs with the transaction before commit.
    SetRunnerChunks {
        chunks: Vec<pixia_ir::RunnerChunk>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    /// Replaces the arena shooter wave table + optional boss config (stage 23).
    SetShooterWaves {
        waves: Vec<pixia_ir::ShooterWave>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boss: Option<pixia_ir::ShooterBoss>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    /// Global template difficulty knob (stage 25).
    SetDifficulty {
        difficulty: f32,
    },
    /// Replaces an enemy's brain tuning (stage 25).
    SetEnemyAi {
        entity: Id,
        ai: EnemyAi,
    },
    /// Replaces an enemy's waypoint path hints (stage 25).
    SetAiWaypoints {
        entity: Id,
        waypoints: Vec<AiWaypoint>,
    },
    /// Replaces an entity's boss phase card stacks (stage 25).
    SetBossPattern {
        entity: Id,
        phases: Vec<BossPhase>,
    },
    /// Replaces an entity's particle emitter settings (stage 26).
    SetParticleEmitter {
        entity: Id,
        emitter: ParticleEmitter,
    },
    /// Replaces a scene's weather particle settings (stage 26).
    SetSceneWeather {
        scene: Id,
        weather: Option<WeatherSettings>,
    },
    /// Replaces an entity's NPC interaction settings (stage 27).
    SetNpc {
        entity: Id,
        npc: Npc,
    },
    /// Replaces player-facing save system options (stage 28).
    SetPersistence {
        settings: PersistenceSettings,
    },
    /// Replaces or clears the level map screen template (stage 28).
    SetLevelMap {
        level_map: Option<LevelMap>,
    },
    /// Replaces or wipes project-local assistant memory notes (stage 33).
    SetAgentMemory {
        notes: Vec<String>,
    },
    /// Replaces phone/tablet orientation, safe area and low-tier defaults (stage 41).
    SetMobileSettings {
        settings: MobileSettings,
    },
    /// Replaces the editable on-screen touch control layout (stage 41).
    SetTouchControls {
        controls: Vec<TouchControl>,
    },
    /// Replaces the localization string table (stage 45).
    SetStrings {
        entries: Vec<LocaleEntry>,
    },
    /// Scans UI/dialogue/quest/item/NPC text into the string table (stage 45).
    ExtractStrings,
    AddDialogue {
        dialogue: Dialogue,
    },
    RemoveDialogue {
        dialogue: Dialogue,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetDialogue {
        dialogue: Dialogue,
    },
    AddQuest {
        quest: Quest,
    },
    RemoveQuest {
        quest: Quest,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetQuest {
        quest: Quest,
    },
    AddItem {
        item: ItemDef,
    },
    RemoveItem {
        item: ItemDef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetItem {
        item: ItemDef,
    },
    AddUiScreen {
        screen: UiScreen,
    },
    RemoveUiScreen {
        screen: UiScreen,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
    },
    SetUiScreen {
        screen: UiScreen,
    },
    SetVariable {
        variable: Variable,
    },
    RemoveVariable {
        variable: Variable,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        restore_next_id: Option<u64>,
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

fn layer_position(project: &Project, scene: Id, layer: Id) -> Result<(usize, usize), CommandError> {
    let scene_index = scene_idx(project, scene)?;
    let layer_index = project.scenes[scene_index]
        .layers
        .iter()
        .position(|item| item.id == layer)
        .ok_or(CommandError::LayerNotFound { scene, layer })?;
    Ok((scene_index, layer_index))
}

fn layer_ref(project: &Project, scene: Id, layer: Id) -> Result<&TileLayer, CommandError> {
    let (si, li) = layer_position(project, scene, layer)?;
    Ok(&project.scenes[si].layers[li])
}

fn tile_dimensions(scene: &Scene, layer: &TileLayer) -> (u32, u32) {
    (
        scene.size.width.div_ceil(layer.tile_size),
        scene.size.height.div_ceil(layer.tile_size),
    )
}

fn layer_tiles_map(layer: &TileLayer) -> BTreeMap<(u32, u32), u16> {
    layer
        .iter_cells()
        .map(|cell| ((cell.y, cell.x), cell.tile))
        .collect()
}

fn diff_tile_cells(before: &TileLayer, after: &TileLayer, use_after_value: bool) -> Vec<TileCell> {
    let before_map = layer_tiles_map(before);
    let after_map = layer_tiles_map(after);
    let mut keys: BTreeSet<(u32, u32)> = BTreeSet::new();
    keys.extend(before_map.keys().copied());
    keys.extend(after_map.keys().copied());
    let mut cells = Vec::new();
    for (y, x) in keys {
        let old = before_map.get(&(y, x)).copied().unwrap_or(0);
        let new = after_map.get(&(y, x)).copied().unwrap_or(0);
        if old != new {
            cells.push(TileCell {
                x,
                y,
                tile: if use_after_value { new } else { old },
            });
        }
    }
    cells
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
                project.scenes[si]
                    .entities
                    .sort_by_key(|item| item.id.raw());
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
            Self::PaintTiles {
                scene,
                layer,
                cells,
            } => {
                if cells.is_empty() {
                    return Err(CommandError::EmptyTileCells);
                }
                let (si, li) = layer_position(project, *scene, *layer)?;
                let (cols, rows) = {
                    let scene_ref = &project.scenes[si];
                    tile_dimensions(scene_ref, &scene_ref.layers[li])
                };
                for cell in cells {
                    if cell.x >= cols || cell.y >= rows {
                        return Err(CommandError::TileOutOfBounds {
                            x: cell.x,
                            y: cell.y,
                        });
                    }
                }
                let layer_mut = &mut project.scenes[si].layers[li];
                for cell in cells {
                    layer_mut.set_tile(cell.x, cell.y, cell.tile);
                }
            }
            Self::FillTiles {
                scene,
                layer,
                start_x,
                start_y,
                tile,
            } => {
                let (si, li) = layer_position(project, *scene, *layer)?;
                let (cols, rows, target) = {
                    let scene_ref = &project.scenes[si];
                    let layer_ref = &scene_ref.layers[li];
                    let (cols, rows) = tile_dimensions(scene_ref, layer_ref);
                    let target = layer_ref.get_tile(*start_x, *start_y);
                    (cols, rows, target)
                };
                if *start_x >= cols || *start_y >= rows {
                    return Err(CommandError::TileOutOfBounds {
                        x: *start_x,
                        y: *start_y,
                    });
                }
                if target == *tile {
                    return Err(CommandError::NoChange);
                }
                let mut visited: BTreeSet<(u32, u32)> = BTreeSet::new();
                let mut queue: VecDeque<(u32, u32)> = VecDeque::new();
                let mut region: Vec<(u32, u32)> = Vec::new();
                visited.insert((*start_x, *start_y));
                queue.push_back((*start_x, *start_y));
                while let Some((x, y)) = queue.pop_front() {
                    region.push((x, y));
                    let neighbours = [
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ];
                    for (nx, ny) in neighbours {
                        if nx >= cols || ny >= rows {
                            continue;
                        }
                        if project.scenes[si].layers[li].get_tile(nx, ny) != target {
                            continue;
                        }
                        if visited.insert((nx, ny)) {
                            queue.push_back((nx, ny));
                        }
                    }
                }
                let layer_mut = &mut project.scenes[si].layers[li];
                for (x, y) in region {
                    layer_mut.set_tile(x, y, *tile);
                }
            }
            Self::AttachBehaviour { behaviour } => {
                if behaviour.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        behaviour.id,
                    )));
                }
                if project
                    .behaviours
                    .iter()
                    .any(|existing| existing.id == behaviour.id)
                {
                    return Err(CommandError::BehaviourAlreadyExists(behaviour.id));
                }
                project.behaviours.push(behaviour.clone());
                project.behaviours.sort_by_key(|b| b.id.raw());
                if behaviour.id.raw() >= project.next_id {
                    project.next_id = behaviour.id.raw() + 1;
                }
            }
            Self::DetachBehaviour { behaviour } => {
                let before_len = project.behaviours.len();
                project.behaviours.retain(|item| item.id != behaviour.id);
                if project.behaviours.len() == before_len {
                    return Err(CommandError::BehaviourNotFound(behaviour.id));
                }
            }
            Self::EditBehaviourGraph { behaviour, cards } => {
                let target = project
                    .behaviours
                    .iter_mut()
                    .find(|item| item.id == *behaviour)
                    .ok_or(CommandError::BehaviourNotFound(*behaviour))?;
                if target.cards == *cards {
                    return Err(CommandError::NoChange);
                }
                target.cards = cards.clone();
            }
            Self::SetBehaviourScript { behaviour, script } => {
                let target = project
                    .behaviours
                    .iter_mut()
                    .find(|item| item.id == *behaviour)
                    .ok_or(CommandError::BehaviourNotFound(*behaviour))?;
                if target.script == *script {
                    return Err(CommandError::NoChange);
                }
                target.script = script.clone();
            }
            Self::AddAsset { asset } => {
                if project.assets.iter().any(|item| item.id == asset.id) {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        asset.id,
                    )));
                }
                project.assets.push(asset.clone());
                if asset.id.raw() >= project.next_id {
                    project.next_id = asset.id.raw() + 1;
                }
            }
            Self::RemoveAsset {
                asset,
                restore_next_id,
            } => {
                let before_len = project.assets.len();
                project.assets.retain(|item| item.id != asset.id);
                if project.assets.len() == before_len {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        asset.id,
                    )));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::CreateScene { scene } => {
                if project.scenes.iter().any(|item| item.id == scene.id) {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        scene.id,
                    )));
                }
                project.scenes.push(scene.clone());
                project.scenes.sort_by_key(|item| item.id.raw());
                let max_id = scene
                    .layers
                    .iter()
                    .map(|layer| layer.id.raw())
                    .chain(scene.entities.iter().map(|entity| entity.id.raw()))
                    .chain(std::iter::once(scene.id.raw()))
                    .max()
                    .unwrap_or(0);
                if max_id >= project.next_id {
                    project.next_id = max_id + 1;
                }
            }
            Self::DeleteScene {
                scene,
                restore_next_id,
            } => {
                if project.scenes.len() <= 1 {
                    return Err(CommandError::SceneNotFound(scene.id));
                }
                let before_len = project.scenes.len();
                project.scenes.retain(|item| item.id != scene.id);
                if project.scenes.len() == before_len {
                    return Err(CommandError::SceneNotFound(scene.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::AddLayer { scene, layer } => {
                let si = scene_idx(project, *scene)?;
                project.scenes[si].layers.push(layer.clone());
                if layer.id.raw() >= project.next_id {
                    project.next_id = layer.id.raw() + 1;
                }
            }
            Self::RemoveLayer {
                scene,
                layer,
                restore_next_id,
            } => {
                let si = scene_idx(project, *scene)?;
                let before_len = project.scenes[si].layers.len();
                project.scenes[si].layers.retain(|item| item.id != layer.id);
                if project.scenes[si].layers.len() == before_len {
                    return Err(CommandError::LayerNotFound {
                        scene: *scene,
                        layer: layer.id,
                    });
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::ResizeScene {
                scene,
                width,
                height,
            } => {
                let si = scene_idx(project, *scene)?;
                project.scenes[si].size.width = *width;
                project.scenes[si].size.height = *height;
            }
            Self::SetSceneBackground { scene, background } => {
                let si = scene_idx(project, *scene)?;
                project.scenes[si].background = background.clone();
            }
            Self::AddAnimation { animation } => {
                if animation.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        animation.id,
                    )));
                }
                if project
                    .animations
                    .iter()
                    .any(|item| item.id == animation.id)
                {
                    return Err(CommandError::AnimationAlreadyExists(animation.id));
                }
                project.animations.push(animation.clone());
                project.animations.sort_by_key(|item| item.id.raw());
                if animation.id.raw() >= project.next_id {
                    project.next_id = animation.id.raw() + 1;
                }
            }
            Self::RemoveAnimation {
                animation,
                restore_next_id,
            } => {
                let before = project.animations.len();
                project.animations.retain(|item| item.id != animation.id);
                if project.animations.len() == before {
                    return Err(CommandError::AnimationNotFound(animation.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetAnimation { animation } => {
                let target = project
                    .animations
                    .iter_mut()
                    .find(|item| item.id == animation.id)
                    .ok_or(CommandError::AnimationNotFound(animation.id))?;
                if *target == *animation {
                    return Err(CommandError::NoChange);
                }
                *target = animation.clone();
            }
            Self::AddStateMachine { machine } => {
                if machine.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        machine.id,
                    )));
                }
                if project
                    .state_machines
                    .iter()
                    .any(|item| item.id == machine.id)
                {
                    return Err(CommandError::StateMachineAlreadyExists(machine.id));
                }
                project.state_machines.push(machine.clone());
                project.state_machines.sort_by_key(|item| item.id.raw());
                if machine.id.raw() >= project.next_id {
                    project.next_id = machine.id.raw() + 1;
                }
            }
            Self::RemoveStateMachine {
                machine,
                restore_next_id,
            } => {
                let before = project.state_machines.len();
                project.state_machines.retain(|item| item.id != machine.id);
                if project.state_machines.len() == before {
                    return Err(CommandError::StateMachineNotFound(machine.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetStateMachine { machine } => {
                let target = project
                    .state_machines
                    .iter_mut()
                    .find(|item| item.id == machine.id)
                    .ok_or(CommandError::StateMachineNotFound(machine.id))?;
                if *target == *machine {
                    return Err(CommandError::NoChange);
                }
                *target = machine.clone();
            }
            Self::SetLayerSettings {
                scene,
                layer,
                opacity,
                locked,
                parallax_x,
                parallax_y,
                autotile,
            } => {
                let si = scene_idx(project, *scene)?;
                let target = project.scenes[si]
                    .layers
                    .iter_mut()
                    .find(|item| item.id == *layer)
                    .ok_or(CommandError::LayerNotFound {
                        scene: *scene,
                        layer: *layer,
                    })?;
                if target.opacity == *opacity
                    && target.locked == *locked
                    && target.parallax_x == *parallax_x
                    && target.parallax_y == *parallax_y
                    && target.autotile == *autotile
                {
                    return Err(CommandError::NoChange);
                }
                target.opacity = *opacity;
                target.locked = *locked;
                target.parallax_x = *parallax_x;
                target.parallax_y = *parallax_y;
                target.autotile = *autotile;
            }
            Self::SetTileProperties { tile, properties } => {
                if *tile == 0 {
                    return Err(CommandError::Validation(ValidationError::InvalidTilemap {
                        scene: Id(0),
                        layer: Id(0),
                        reason: "tile property override cannot target tile 0".to_string(),
                    }));
                }
                let existing = project
                    .tile_properties
                    .iter()
                    .find(|entry| entry.tile == *tile)
                    .map(|entry| entry.properties.clone());
                if existing == *properties {
                    return Err(CommandError::NoChange);
                }
                project.tile_properties.retain(|entry| entry.tile != *tile);
                if let Some(props) = properties {
                    project.tile_properties.push(TilePropertiesEntry {
                        tile: *tile,
                        properties: props.clone(),
                    });
                    project.tile_properties.sort_by_key(|entry| entry.tile);
                }
            }
            Self::SetSceneCamera { scene, camera } => {
                let si = scene_idx(project, *scene)?;
                if project.scenes[si].camera == *camera {
                    return Err(CommandError::NoChange);
                }
                project.scenes[si].camera = camera.clone();
            }
            Self::SetAudioSettings { settings } => {
                if project.audio == *settings {
                    return Err(CommandError::NoChange);
                }
                project.audio = settings.clone();
            }
            Self::SetSceneMusic { scene, music } => {
                let si = scene_idx(project, *scene)?;
                if project.scenes[si].music == *music {
                    return Err(CommandError::NoChange);
                }
                project.scenes[si].music = *music;
            }
            Self::SetRunnerChunks {
                chunks,
                restore_next_id,
            } => {
                if project.runner_chunks == *chunks && restore_next_id.is_none() {
                    return Err(CommandError::NoChange);
                }
                project.runner_chunks = chunks.clone();
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                } else if let Some(max) = chunks.iter().map(|chunk| chunk.id.raw()).max() {
                    if project.next_id <= max {
                        project.next_id = max + 1;
                    }
                }
            }
            Self::SetShooterWaves {
                waves,
                boss,
                restore_next_id,
            } => {
                if project.shooter_waves == *waves
                    && project.shooter_boss == *boss
                    && restore_next_id.is_none()
                {
                    return Err(CommandError::NoChange);
                }
                project.shooter_waves = waves.clone();
                project.shooter_boss = boss.clone();
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetDifficulty { difficulty } => {
                if project.difficulty == *difficulty {
                    return Err(CommandError::NoChange);
                }
                project.difficulty = *difficulty;
            }
            Self::SetEnemyAi { entity, ai } => {
                let target = entity_mut(project, *entity)?;
                let Some(Component::EnemyAi(current)) = target
                    .components
                    .iter_mut()
                    .find(|c| matches!(c, Component::EnemyAi(_)))
                else {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::EnemyAi,
                    });
                };
                if *current == *ai {
                    return Err(CommandError::NoChange);
                }
                *current = ai.clone();
            }
            Self::SetAiWaypoints { entity, waypoints } => {
                let target = entity_mut(project, *entity)?;
                let Some(Component::EnemyAi(ai)) = target
                    .components
                    .iter_mut()
                    .find(|c| matches!(c, Component::EnemyAi(_)))
                else {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::EnemyAi,
                    });
                };
                if ai.waypoints == *waypoints {
                    return Err(CommandError::NoChange);
                }
                ai.waypoints = waypoints.clone();
            }
            Self::SetParticleEmitter { entity, emitter } => {
                let target = entity_mut(project, *entity)?;
                let Some(Component::ParticleEmitter(current)) = target
                    .components
                    .iter_mut()
                    .find(|c| matches!(c, Component::ParticleEmitter(_)))
                else {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::ParticleEmitter,
                    });
                };
                if *current == *emitter {
                    return Err(CommandError::NoChange);
                }
                *current = emitter.clone();
            }
            Self::SetSceneWeather { scene, weather } => {
                let si = scene_idx(project, *scene)?;
                if project.scenes[si].weather == *weather {
                    return Err(CommandError::NoChange);
                }
                project.scenes[si].weather = weather.clone();
            }
            Self::SetNpc { entity, npc } => {
                let target = entity_mut(project, *entity)?;
                let Some(Component::Npc(current)) = target
                    .components
                    .iter_mut()
                    .find(|c| matches!(c, Component::Npc(_)))
                else {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::Npc,
                    });
                };
                if *current == *npc {
                    return Err(CommandError::NoChange);
                }
                *current = npc.clone();
            }
            Self::SetPersistence { settings } => {
                if project.persistence == *settings {
                    return Err(CommandError::NoChange);
                }
                project.persistence = settings.clone();
            }
            Self::SetLevelMap { level_map } => {
                if project.level_map == *level_map {
                    return Err(CommandError::NoChange);
                }
                project.level_map = level_map.clone();
            }
            Self::SetAgentMemory { notes } => {
                if project.agent_memory == *notes {
                    return Err(CommandError::NoChange);
                }
                project.agent_memory = notes.clone();
            }
            Self::SetMobileSettings { settings } => {
                if project.mobile == *settings {
                    return Err(CommandError::NoChange);
                }
                project.mobile = settings.clone();
            }
            Self::SetTouchControls { controls } => {
                if project.touch_controls == *controls {
                    return Err(CommandError::NoChange);
                }
                project.touch_controls = controls.clone();
            }
            Self::SetStrings { entries } => {
                if project.strings == *entries {
                    return Err(CommandError::NoChange);
                }
                project.strings = entries.clone();
            }
            Self::ExtractStrings => {
                let merged = extract_project_strings(project);
                if merged == project.strings {
                    return Err(CommandError::NoChange);
                }
                project.strings = merged;
            }
            Self::AddDialogue { dialogue } => {
                if dialogue.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        dialogue.id,
                    )));
                }
                if project.dialogues.iter().any(|item| item.id == dialogue.id) {
                    return Err(CommandError::DialogueAlreadyExists(dialogue.id));
                }
                project.dialogues.push(dialogue.clone());
                project.dialogues.sort_by_key(|item| item.id.raw());
                let max_id = dialogue
                    .nodes
                    .iter()
                    .flat_map(|node| {
                        std::iter::once(node.id.raw())
                            .chain(node.choices.iter().map(|choice| choice.id.raw()))
                    })
                    .chain(std::iter::once(dialogue.id.raw()))
                    .max()
                    .unwrap_or(0);
                if max_id >= project.next_id {
                    project.next_id = max_id + 1;
                }
            }
            Self::RemoveDialogue {
                dialogue,
                restore_next_id,
            } => {
                let before = project.dialogues.len();
                project.dialogues.retain(|item| item.id != dialogue.id);
                if project.dialogues.len() == before {
                    return Err(CommandError::DialogueNotFound(dialogue.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetDialogue { dialogue } => {
                let target = project
                    .dialogues
                    .iter_mut()
                    .find(|item| item.id == dialogue.id)
                    .ok_or(CommandError::DialogueNotFound(dialogue.id))?;
                if *target == *dialogue {
                    return Err(CommandError::NoChange);
                }
                *target = dialogue.clone();
                let max_id = dialogue
                    .nodes
                    .iter()
                    .flat_map(|node| {
                        std::iter::once(node.id.raw())
                            .chain(node.choices.iter().map(|choice| choice.id.raw()))
                    })
                    .max()
                    .unwrap_or(0);
                if max_id >= project.next_id {
                    project.next_id = max_id + 1;
                }
            }
            Self::AddQuest { quest } => {
                if quest.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        quest.id,
                    )));
                }
                if project.quests.iter().any(|item| item.id == quest.id) {
                    return Err(CommandError::QuestAlreadyExists(quest.id));
                }
                project.quests.push(quest.clone());
                project.quests.sort_by_key(|item| item.id.raw());
                if quest.id.raw() >= project.next_id {
                    project.next_id = quest.id.raw() + 1;
                }
            }
            Self::RemoveQuest {
                quest,
                restore_next_id,
            } => {
                let before = project.quests.len();
                project.quests.retain(|item| item.id != quest.id);
                if project.quests.len() == before {
                    return Err(CommandError::QuestNotFound(quest.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetQuest { quest } => {
                let target = project
                    .quests
                    .iter_mut()
                    .find(|item| item.id == quest.id)
                    .ok_or(CommandError::QuestNotFound(quest.id))?;
                if *target == *quest {
                    return Err(CommandError::NoChange);
                }
                *target = quest.clone();
            }
            Self::AddItem { item } => {
                if item.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        item.id,
                    )));
                }
                if project.items.iter().any(|existing| existing.id == item.id) {
                    return Err(CommandError::ItemAlreadyExists(item.id));
                }
                project.items.push(item.clone());
                project.items.sort_by_key(|existing| existing.id.raw());
                if item.id.raw() >= project.next_id {
                    project.next_id = item.id.raw() + 1;
                }
            }
            Self::RemoveItem {
                item,
                restore_next_id,
            } => {
                let before = project.items.len();
                project.items.retain(|existing| existing.id != item.id);
                if project.items.len() == before {
                    return Err(CommandError::ItemNotFound(item.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetItem { item } => {
                let target = project
                    .items
                    .iter_mut()
                    .find(|existing| existing.id == item.id)
                    .ok_or(CommandError::ItemNotFound(item.id))?;
                if *target == *item {
                    return Err(CommandError::NoChange);
                }
                *target = item.clone();
            }
            Self::SetBossPattern { entity, phases } => {
                let target = entity_mut(project, *entity)?;
                let Some(Component::BossPattern(boss)) = target
                    .components
                    .iter_mut()
                    .find(|c| matches!(c, Component::BossPattern(_)))
                else {
                    return Err(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::BossPattern,
                    });
                };
                if boss.phases == *phases {
                    return Err(CommandError::NoChange);
                }
                boss.phases = phases.clone();
            }
            Self::AddUiScreen { screen } => {
                if screen.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        screen.id,
                    )));
                }
                if project.ui_screens.iter().any(|item| item.id == screen.id) {
                    return Err(CommandError::UiScreenAlreadyExists(screen.id));
                }
                project.ui_screens.push(screen.clone());
                project.ui_screens.sort_by_key(|item| item.id.raw());
                let max_id = screen
                    .widgets
                    .iter()
                    .map(|widget| widget.id.raw())
                    .chain(std::iter::once(screen.id.raw()))
                    .max()
                    .unwrap_or(0);
                if max_id >= project.next_id {
                    project.next_id = max_id + 1;
                }
            }
            Self::RemoveUiScreen {
                screen,
                restore_next_id,
            } => {
                let before = project.ui_screens.len();
                project.ui_screens.retain(|item| item.id != screen.id);
                if project.ui_screens.len() == before {
                    return Err(CommandError::UiScreenNotFound(screen.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
            }
            Self::SetUiScreen { screen } => {
                let target = project
                    .ui_screens
                    .iter_mut()
                    .find(|item| item.id == screen.id)
                    .ok_or(CommandError::UiScreenNotFound(screen.id))?;
                if *target == *screen {
                    return Err(CommandError::NoChange);
                }
                *target = screen.clone();
                let max_id = screen
                    .widgets
                    .iter()
                    .map(|widget| widget.id.raw())
                    .max()
                    .unwrap_or(0);
                if max_id >= project.next_id {
                    project.next_id = max_id + 1;
                }
            }
            Self::SetVariable { variable } => {
                if variable.id.is_zero() {
                    return Err(CommandError::Validation(ValidationError::InvalidId(
                        variable.id,
                    )));
                }
                if let Some(target) = project
                    .variables
                    .iter_mut()
                    .find(|item| item.id == variable.id)
                {
                    if *target == *variable {
                        return Err(CommandError::NoChange);
                    }
                    *target = variable.clone();
                } else {
                    project.variables.push(variable.clone());
                    project.variables.sort_by_key(|item| item.id.raw());
                    if variable.id.raw() >= project.next_id {
                        project.next_id = variable.id.raw() + 1;
                    }
                }
            }
            Self::RemoveVariable {
                variable,
                restore_next_id,
            } => {
                let before = project.variables.len();
                project.variables.retain(|item| item.id != variable.id);
                if project.variables.len() == before {
                    return Err(CommandError::VariableNotFound(variable.id));
                }
                if let Some(next_id) = restore_next_id {
                    project.next_id = *next_id;
                }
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
            Self::PaintTiles { .. } => "نقاشی کاشی‌ها".to_string(),
            Self::FillTiles { .. } => "پر کردن محدوده".to_string(),
            Self::AttachBehaviour { behaviour } => format!("ساختن رفتار «{}»", behaviour.name),
            Self::DetachBehaviour { behaviour } => format!("برداشتن رفتار «{}»", behaviour.name),
            Self::EditBehaviourGraph { .. } => "ویرایش کارت‌های رفتار".to_string(),
            Self::SetBehaviourScript { script, .. } => {
                if script.is_some() {
                    "نوشتن کد رفتار".to_string()
                } else {
                    "پاک کردن کد رفتار".to_string()
                }
            }
            Self::AddAsset { asset } => format!("افزودن دارایی «{}»", asset.name),
            Self::RemoveAsset { asset, .. } => format!("برداشتن دارایی «{}»", asset.name),
            Self::CreateScene { scene } => format!("ساختن صحنهٔ «{}»", scene.name),
            Self::DeleteScene { scene, .. } => format!("حذف صحنهٔ «{}»", scene.name),
            Self::AddLayer { layer, .. } => format!("افزودن لایهٔ «{}»", layer.name),
            Self::RemoveLayer { layer, .. } => format!("برداشتن لایهٔ «{}»", layer.name),
            Self::ResizeScene { .. } => "تغییر اندازهٔ صحنه".to_string(),
            Self::SetSceneBackground { .. } => "تغییر پس‌زمینهٔ صحنه".to_string(),
            Self::AddAnimation { animation } => format!("ساختن انیمیشن «{}»", animation.name),
            Self::RemoveAnimation { animation, .. } => {
                format!("برداشتن انیمیشن «{}»", animation.name)
            }
            Self::SetAnimation { animation } => format!("ویرایش انیمیشن «{}»", animation.name),
            Self::AddStateMachine { machine } => format!("ساختن ماشین حالت «{}»", machine.name),
            Self::RemoveStateMachine { machine, .. } => {
                format!("برداشتن ماشین حالت «{}»", machine.name)
            }
            Self::SetStateMachine { machine } => {
                format!("ویرایش ماشین حالت «{}»", machine.name)
            }
            Self::SetLayerSettings { .. } => "تغییر تنظیمات لایه".to_string(),
            Self::SetTileProperties { tile, .. } => format!("تغییر ویژگی کاشی {tile}"),
            Self::SetSceneCamera { .. } => "تنظیم دوربین صحنه".to_string(),
            Self::SetAudioSettings { .. } => "تنظیم صدای بازی".to_string(),
            Self::SetSceneMusic { .. } => "انتخاب موسیقی صحنه".to_string(),
            Self::SetRunnerChunks { .. } => "تنظیم قطعه‌های دونده".to_string(),
            Self::SetShooterWaves { .. } => "تنظیم موج‌های تیراندازی".to_string(),
            Self::SetDifficulty { .. } => "تنظیم سختی بازی".to_string(),
            Self::SetEnemyAi { .. } => "تنظیم مغز دشمن".to_string(),
            Self::SetAiWaypoints { .. } => "ویرایش مسیر گشت".to_string(),
            Self::SetBossPattern { .. } => "ویرایش مراحل رئیس".to_string(),
            Self::SetParticleEmitter { .. } => "تنظیم ذره‌ساز".to_string(),
            Self::SetSceneWeather { .. } => "تنظیم آب‌وهوای صحنه".to_string(),
            Self::SetNpc { .. } => "تنظیم گفت‌وگوی NPC".to_string(),
            Self::SetPersistence { .. } => "تنظیم ذخیرهٔ بازی".to_string(),
            Self::SetLevelMap { .. } => "تنظیم نقشهٔ مراحل".to_string(),
            Self::SetAgentMemory { .. } => "تنظیم حافظهٔ دستیار".to_string(),
            Self::SetMobileSettings { .. } => "تنظیم نمایش موبایل".to_string(),
            Self::SetTouchControls { .. } => "تنظیم دکمه‌های لمسی".to_string(),
            Self::SetStrings { .. } => "ویرایش جدول ترجمه".to_string(),
            Self::ExtractStrings => "استخراج متن‌ها به جدول ترجمه".to_string(),
            Self::AddDialogue { dialogue } => format!("ساختن گفت‌وگو «{}»", dialogue.name),
            Self::RemoveDialogue { dialogue, .. } => {
                format!("برداشتن گفت‌وگوی «{}»", dialogue.name)
            }
            Self::SetDialogue { dialogue } => format!("ویرایش گفت‌وگوی «{}»", dialogue.name),
            Self::AddQuest { quest } => format!("ساختن مأموریت «{}»", quest.name_fa),
            Self::RemoveQuest { quest, .. } => {
                format!("برداشتن مأموریت «{}»", quest.name_fa)
            }
            Self::SetQuest { quest } => format!("ویرایش مأموریت «{}»", quest.name_fa),
            Self::AddItem { item } => format!("ساختن آیتم «{}»", item.name_fa),
            Self::RemoveItem { item, .. } => format!("برداشتن آیتم «{}»", item.name_fa),
            Self::SetItem { item } => format!("ویرایش آیتم «{}»", item.name_fa),
            Self::AddUiScreen { screen } => format!("ساختن صفحهٔ «{}»", screen.name),
            Self::RemoveUiScreen { screen, .. } => format!("برداشتن صفحهٔ «{}»", screen.name),
            Self::SetUiScreen { screen } => format!("ویرایش صفحهٔ «{}»", screen.name),
            Self::SetVariable { variable } => format!("تنظیم متغیر «{}»", variable.name),
            Self::RemoveVariable { variable, .. } => {
                format!("برداشتن متغیر «{}»", variable.name)
            }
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
            Self::PaintTiles { .. } => "Paint tiles".to_string(),
            Self::FillTiles { .. } => "Fill tiles".to_string(),
            Self::AttachBehaviour { behaviour } => {
                format!("Create behaviour \"{}\"", behaviour.name)
            }
            Self::DetachBehaviour { behaviour } => {
                format!("Remove behaviour \"{}\"", behaviour.name)
            }
            Self::EditBehaviourGraph { .. } => "Edit behaviour cards".to_string(),
            Self::SetBehaviourScript { script, .. } => {
                if script.is_some() {
                    "Write behaviour code".to_string()
                } else {
                    "Clear behaviour code".to_string()
                }
            }
            Self::AddAsset { asset } => format!("Add asset \"{}\"", asset.name),
            Self::RemoveAsset { asset, .. } => format!("Remove asset \"{}\"", asset.name),
            Self::CreateScene { scene } => format!("Create scene \"{}\"", scene.name),
            Self::DeleteScene { scene, .. } => format!("Delete scene \"{}\"", scene.name),
            Self::AddLayer { layer, .. } => format!("Add layer \"{}\"", layer.name),
            Self::RemoveLayer { layer, .. } => format!("Remove layer \"{}\"", layer.name),
            Self::ResizeScene { .. } => "Resize scene".to_string(),
            Self::SetSceneBackground { .. } => "Set scene background".to_string(),
            Self::AddAnimation { animation } => format!("Create animation \"{}\"", animation.name),
            Self::RemoveAnimation { animation, .. } => {
                format!("Remove animation \"{}\"", animation.name)
            }
            Self::SetAnimation { animation } => format!("Edit animation \"{}\"", animation.name),
            Self::AddStateMachine { machine } => {
                format!("Create state machine \"{}\"", machine.name)
            }
            Self::RemoveStateMachine { machine, .. } => {
                format!("Remove state machine \"{}\"", machine.name)
            }
            Self::SetStateMachine { machine } => {
                format!("Edit state machine \"{}\"", machine.name)
            }
            Self::SetLayerSettings { .. } => "Change layer settings".to_string(),
            Self::SetTileProperties { tile, .. } => format!("Change tile {tile} properties"),
            Self::SetSceneCamera { .. } => "Adjust scene camera".to_string(),
            Self::SetAudioSettings { .. } => "Adjust game audio".to_string(),
            Self::SetSceneMusic { .. } => "Choose scene music".to_string(),
            Self::SetRunnerChunks { .. } => "Edit runner chunks".to_string(),
            Self::SetShooterWaves { .. } => "Edit shooter waves".to_string(),
            Self::SetDifficulty { .. } => "Adjust game difficulty".to_string(),
            Self::SetEnemyAi { .. } => "Tune enemy brain".to_string(),
            Self::SetAiWaypoints { .. } => "Edit patrol path".to_string(),
            Self::SetBossPattern { .. } => "Edit boss phases".to_string(),
            Self::SetParticleEmitter { .. } => "Tune particle emitter".to_string(),
            Self::SetSceneWeather { .. } => "Adjust scene weather".to_string(),
            Self::SetNpc { .. } => "Tune NPC dialogue".to_string(),
            Self::SetPersistence { .. } => "Tune game save options".to_string(),
            Self::SetLevelMap { .. } => "Tune level map".to_string(),
            Self::SetAgentMemory { .. } => "Tune assistant memory".to_string(),
            Self::SetMobileSettings { .. } => "Tune phone display".to_string(),
            Self::SetTouchControls { .. } => "Tune touch controls".to_string(),
            Self::SetStrings { .. } => "Edit string table".to_string(),
            Self::ExtractStrings => "Extract text to string table".to_string(),
            Self::AddDialogue { dialogue } => format!("Create dialogue \"{}\"", dialogue.name),
            Self::RemoveDialogue { dialogue, .. } => {
                format!("Remove dialogue \"{}\"", dialogue.name)
            }
            Self::SetDialogue { dialogue } => format!("Edit dialogue \"{}\"", dialogue.name),
            Self::AddQuest { quest } => format!("Create quest \"{}\"", quest.name_en),
            Self::RemoveQuest { quest, .. } => format!("Remove quest \"{}\"", quest.name_en),
            Self::SetQuest { quest } => format!("Edit quest \"{}\"", quest.name_en),
            Self::AddItem { item } => format!("Create item \"{}\"", item.name_en),
            Self::RemoveItem { item, .. } => format!("Remove item \"{}\"", item.name_en),
            Self::SetItem { item } => format!("Edit item \"{}\"", item.name_en),
            Self::AddUiScreen { screen } => format!("Create screen \"{}\"", screen.name),
            Self::RemoveUiScreen { screen, .. } => format!("Remove screen \"{}\"", screen.name),
            Self::SetUiScreen { screen } => format!("Edit screen \"{}\"", screen.name),
            Self::SetVariable { variable } => format!("Set variable \"{}\"", variable.name),
            Self::RemoveVariable { variable, .. } => {
                format!("Remove variable \"{}\"", variable.name)
            }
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

    fn inverse(&self, before: &Project, after: &Project) -> Result<Self, CommandError> {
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
            Self::PaintTiles {
                scene,
                layer,
                cells,
            } => {
                let target = layer_ref(before, *scene, *layer)?;
                let mut coordinates: BTreeSet<(u32, u32)> = BTreeSet::new();
                for cell in cells {
                    coordinates.insert((cell.y, cell.x));
                }
                let old_cells = coordinates
                    .into_iter()
                    .map(|(y, x)| TileCell {
                        x,
                        y,
                        tile: target.get_tile(x, y),
                    })
                    .collect();
                Ok(Self::PaintTiles {
                    scene: *scene,
                    layer: *layer,
                    cells: old_cells,
                })
            }
            Self::FillTiles { scene, layer, .. } => {
                let before_layer = layer_ref(before, *scene, *layer)?;
                let after_layer = layer_ref(after, *scene, *layer)?;
                let old_cells = diff_tile_cells(before_layer, after_layer, false);
                if old_cells.is_empty() {
                    return Err(CommandError::InverseUnavailable(
                        "fill changed no cells".to_string(),
                    ));
                }
                Ok(Self::PaintTiles {
                    scene: *scene,
                    layer: *layer,
                    cells: old_cells,
                })
            }
            Self::AttachBehaviour { behaviour } => Ok(Self::DetachBehaviour {
                behaviour: behaviour.clone(),
            }),
            Self::DetachBehaviour { behaviour } => Ok(Self::AttachBehaviour {
                behaviour: behaviour.clone(),
            }),
            Self::EditBehaviourGraph { behaviour, .. } => {
                let old = before
                    .behaviours
                    .iter()
                    .find(|item| item.id == *behaviour)
                    .ok_or(CommandError::BehaviourNotFound(*behaviour))?
                    .cards
                    .clone();
                Ok(Self::EditBehaviourGraph {
                    behaviour: *behaviour,
                    cards: old,
                })
            }
            Self::SetBehaviourScript { behaviour, .. } => {
                let old = before
                    .behaviours
                    .iter()
                    .find(|item| item.id == *behaviour)
                    .ok_or(CommandError::BehaviourNotFound(*behaviour))?
                    .script
                    .clone();
                Ok(Self::SetBehaviourScript {
                    behaviour: *behaviour,
                    script: old,
                })
            }
            Self::AddAsset { asset } => Ok(Self::RemoveAsset {
                asset: asset.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveAsset { asset, .. } => Ok(Self::AddAsset {
                asset: asset.clone(),
            }),
            Self::CreateScene { scene } => Ok(Self::DeleteScene {
                scene: scene.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::DeleteScene { scene, .. } => Ok(Self::CreateScene {
                scene: scene.clone(),
            }),
            Self::AddLayer { scene, layer } => Ok(Self::RemoveLayer {
                scene: *scene,
                layer: layer.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveLayer { scene, layer, .. } => Ok(Self::AddLayer {
                scene: *scene,
                layer: layer.clone(),
            }),
            Self::ResizeScene { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::ResizeScene {
                    scene: *scene,
                    width: before.scenes[si].size.width,
                    height: before.scenes[si].size.height,
                })
            }
            Self::SetSceneBackground { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::SetSceneBackground {
                    scene: *scene,
                    background: before.scenes[si].background.clone(),
                })
            }
            Self::AddAnimation { animation } => Ok(Self::RemoveAnimation {
                animation: animation.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveAnimation { animation, .. } => Ok(Self::AddAnimation {
                animation: animation.clone(),
            }),
            Self::SetAnimation { animation } => {
                let old = before
                    .animations
                    .iter()
                    .find(|item| item.id == animation.id)
                    .ok_or(CommandError::AnimationNotFound(animation.id))?
                    .clone();
                Ok(Self::SetAnimation { animation: old })
            }
            Self::AddStateMachine { machine } => Ok(Self::RemoveStateMachine {
                machine: machine.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveStateMachine { machine, .. } => Ok(Self::AddStateMachine {
                machine: machine.clone(),
            }),
            Self::SetStateMachine { machine } => {
                let old = before
                    .state_machines
                    .iter()
                    .find(|item| item.id == machine.id)
                    .ok_or(CommandError::StateMachineNotFound(machine.id))?
                    .clone();
                Ok(Self::SetStateMachine { machine: old })
            }
            Self::SetLayerSettings { scene, layer, .. } => {
                let old = before
                    .scenes
                    .iter()
                    .find(|item| item.id == *scene)
                    .and_then(|item| item.layers.iter().find(|l| l.id == *layer))
                    .ok_or(CommandError::LayerNotFound {
                        scene: *scene,
                        layer: *layer,
                    })?;
                Ok(Self::SetLayerSettings {
                    scene: *scene,
                    layer: *layer,
                    opacity: old.opacity,
                    locked: old.locked,
                    parallax_x: old.parallax_x,
                    parallax_y: old.parallax_y,
                    autotile: old.autotile,
                })
            }
            Self::SetTileProperties { tile, .. } => {
                let old = before
                    .tile_properties
                    .iter()
                    .find(|entry| entry.tile == *tile)
                    .map(|entry| entry.properties.clone());
                Ok(Self::SetTileProperties {
                    tile: *tile,
                    properties: old,
                })
            }
            Self::SetSceneCamera { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::SetSceneCamera {
                    scene: *scene,
                    camera: before.scenes[si].camera.clone(),
                })
            }
            Self::SetAudioSettings { .. } => Ok(Self::SetAudioSettings {
                settings: before.audio.clone(),
            }),
            Self::SetSceneMusic { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::SetSceneMusic {
                    scene: *scene,
                    music: before.scenes[si].music,
                })
            }
            Self::SetRunnerChunks { .. } => Ok(Self::SetRunnerChunks {
                chunks: before.runner_chunks.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::SetShooterWaves { .. } => Ok(Self::SetShooterWaves {
                waves: before.shooter_waves.clone(),
                boss: before.shooter_boss.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::SetDifficulty { .. } => Ok(Self::SetDifficulty {
                difficulty: before.difficulty,
            }),
            Self::SetEnemyAi { entity, .. } => {
                let old = entity_ref(before, *entity)?
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::EnemyAi(ai) = component {
                            Some(ai.clone())
                        } else {
                            None
                        }
                    })
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::EnemyAi,
                    })?;
                Ok(Self::SetEnemyAi {
                    entity: *entity,
                    ai: old,
                })
            }
            Self::SetAiWaypoints { entity, .. } => {
                let old = entity_ref(before, *entity)?
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::EnemyAi(ai) = component {
                            Some(ai.waypoints.clone())
                        } else {
                            None
                        }
                    })
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::EnemyAi,
                    })?;
                Ok(Self::SetAiWaypoints {
                    entity: *entity,
                    waypoints: old,
                })
            }
            Self::SetParticleEmitter { entity, .. } => {
                let old = entity_ref(before, *entity)?
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::ParticleEmitter(emitter) = component {
                            Some(emitter.clone())
                        } else {
                            None
                        }
                    })
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::ParticleEmitter,
                    })?;
                Ok(Self::SetParticleEmitter {
                    entity: *entity,
                    emitter: old,
                })
            }
            Self::SetSceneWeather { scene, .. } => {
                let si = scene_idx(before, *scene)?;
                Ok(Self::SetSceneWeather {
                    scene: *scene,
                    weather: before.scenes[si].weather.clone(),
                })
            }
            Self::SetNpc { entity, .. } => {
                let old = entity_ref(before, *entity)?
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::Npc(npc) = component {
                            Some(npc.clone())
                        } else {
                            None
                        }
                    })
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::Npc,
                    })?;
                Ok(Self::SetNpc {
                    entity: *entity,
                    npc: old,
                })
            }
            Self::SetPersistence { .. } => Ok(Self::SetPersistence {
                settings: before.persistence.clone(),
            }),
            Self::SetLevelMap { .. } => Ok(Self::SetLevelMap {
                level_map: before.level_map.clone(),
            }),
            Self::SetAgentMemory { .. } => Ok(Self::SetAgentMemory {
                notes: before.agent_memory.clone(),
            }),
            Self::SetMobileSettings { .. } => Ok(Self::SetMobileSettings {
                settings: before.mobile.clone(),
            }),
            Self::SetTouchControls { .. } => Ok(Self::SetTouchControls {
                controls: before.touch_controls.clone(),
            }),
            Self::SetStrings { .. } | Self::ExtractStrings => Ok(Self::SetStrings {
                entries: before.strings.clone(),
            }),
            Self::AddDialogue { dialogue } => Ok(Self::RemoveDialogue {
                dialogue: dialogue.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveDialogue { dialogue, .. } => Ok(Self::AddDialogue {
                dialogue: dialogue.clone(),
            }),
            Self::SetDialogue { dialogue } => {
                let old = before
                    .dialogues
                    .iter()
                    .find(|item| item.id == dialogue.id)
                    .ok_or(CommandError::DialogueNotFound(dialogue.id))?
                    .clone();
                Ok(Self::SetDialogue { dialogue: old })
            }
            Self::AddQuest { quest } => Ok(Self::RemoveQuest {
                quest: quest.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveQuest { quest, .. } => Ok(Self::AddQuest {
                quest: quest.clone(),
            }),
            Self::SetQuest { quest } => {
                let old = before
                    .quests
                    .iter()
                    .find(|item| item.id == quest.id)
                    .ok_or(CommandError::QuestNotFound(quest.id))?
                    .clone();
                Ok(Self::SetQuest { quest: old })
            }
            Self::AddItem { item } => Ok(Self::RemoveItem {
                item: item.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveItem { item, .. } => Ok(Self::AddItem { item: item.clone() }),
            Self::SetItem { item } => {
                let old = before
                    .items
                    .iter()
                    .find(|existing| existing.id == item.id)
                    .ok_or(CommandError::ItemNotFound(item.id))?
                    .clone();
                Ok(Self::SetItem { item: old })
            }
            Self::SetBossPattern { entity, .. } => {
                let old = entity_ref(before, *entity)?
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::BossPattern(boss) = component {
                            Some(boss.phases.clone())
                        } else {
                            None
                        }
                    })
                    .ok_or(CommandError::ComponentNotFound {
                        entity: *entity,
                        kind: ComponentKind::BossPattern,
                    })?;
                Ok(Self::SetBossPattern {
                    entity: *entity,
                    phases: old,
                })
            }
            Self::AddUiScreen { screen } => Ok(Self::RemoveUiScreen {
                screen: screen.clone(),
                restore_next_id: Some(before.next_id),
            }),
            Self::RemoveUiScreen { screen, .. } => Ok(Self::AddUiScreen {
                screen: screen.clone(),
            }),
            Self::SetUiScreen { screen } => {
                let old = before
                    .ui_screens
                    .iter()
                    .find(|item| item.id == screen.id)
                    .ok_or(CommandError::UiScreenNotFound(screen.id))?
                    .clone();
                Ok(Self::SetUiScreen { screen: old })
            }
            Self::SetVariable { variable } => {
                if let Some(old) = before.variables.iter().find(|item| item.id == variable.id) {
                    Ok(Self::SetVariable {
                        variable: old.clone(),
                    })
                } else {
                    Ok(Self::RemoveVariable {
                        variable: variable.clone(),
                        restore_next_id: Some(before.next_id),
                    })
                }
            }
            Self::RemoveVariable { variable, .. } => Ok(Self::SetVariable {
                variable: variable.clone(),
            }),
        }
    }

    fn changes(&self, before: &Project, after: &Project) -> Vec<ChangeEvent> {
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
            Self::PaintTiles {
                scene,
                layer,
                cells,
            } => {
                vec![ChangeEvent::new(ChangeKind::TilesPainted)
                    .in_scene(*scene)
                    .in_layer(*layer)
                    .with_tiles(cells.clone())]
            }
            Self::FillTiles { scene, layer, .. } => {
                let changed = match (
                    layer_ref(before, *scene, *layer),
                    layer_ref(after, *scene, *layer),
                ) {
                    (Ok(before_layer), Ok(after_layer)) => {
                        diff_tile_cells(before_layer, after_layer, true)
                    }
                    _ => Vec::new(),
                };
                vec![ChangeEvent::new(ChangeKind::TilesPainted)
                    .in_scene(*scene)
                    .in_layer(*layer)
                    .with_tiles(changed)]
            }
            Self::AttachBehaviour { behaviour } => {
                vec![ChangeEvent::new(ChangeKind::BehaviourAttached).on_behaviour(behaviour.id)]
            }
            Self::DetachBehaviour { behaviour } => {
                vec![ChangeEvent::new(ChangeKind::BehaviourDetached).on_behaviour(behaviour.id)]
            }
            Self::EditBehaviourGraph { behaviour, .. } => {
                vec![ChangeEvent::new(ChangeKind::BehaviourEdited).on_behaviour(*behaviour)]
            }
            Self::SetBehaviourScript { behaviour, .. } => {
                vec![ChangeEvent::new(ChangeKind::BehaviourScriptChanged).on_behaviour(*behaviour)]
            }
            Self::AddAsset { asset } => {
                vec![ChangeEvent::new(ChangeKind::AssetAdded).on_entity(asset.id)]
            }
            Self::RemoveAsset { asset, .. } => {
                vec![ChangeEvent::new(ChangeKind::AssetRemoved).on_entity(asset.id)]
            }
            Self::CreateScene { scene } => {
                vec![ChangeEvent::new(ChangeKind::SceneCreated).in_scene(scene.id)]
            }
            Self::DeleteScene { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneDeleted).in_scene(scene.id)]
            }
            Self::AddLayer { scene, layer } => {
                vec![ChangeEvent::new(ChangeKind::LayerAdded)
                    .in_scene(*scene)
                    .in_layer(layer.id)]
            }
            Self::RemoveLayer { scene, layer, .. } => {
                vec![ChangeEvent::new(ChangeKind::LayerRemoved)
                    .in_scene(*scene)
                    .in_layer(layer.id)]
            }
            Self::ResizeScene { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneResized).in_scene(*scene)]
            }
            Self::SetSceneBackground { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneBackgroundSet).in_scene(*scene)]
            }
            Self::AddAnimation { animation } => {
                vec![ChangeEvent::new(ChangeKind::AnimationAdded).on_animation(animation.id)]
            }
            Self::RemoveAnimation { animation, .. } => {
                vec![ChangeEvent::new(ChangeKind::AnimationRemoved).on_animation(animation.id)]
            }
            Self::SetAnimation { animation } => {
                vec![ChangeEvent::new(ChangeKind::AnimationUpdated).on_animation(animation.id)]
            }
            Self::AddStateMachine { machine } => {
                vec![ChangeEvent::new(ChangeKind::StateMachineAdded).on_state_machine(machine.id)]
            }
            Self::RemoveStateMachine { machine, .. } => {
                vec![ChangeEvent::new(ChangeKind::StateMachineRemoved).on_state_machine(machine.id)]
            }
            Self::SetStateMachine { machine } => {
                vec![ChangeEvent::new(ChangeKind::StateMachineUpdated).on_state_machine(machine.id)]
            }
            Self::SetLayerSettings { scene, layer, .. } => {
                vec![ChangeEvent::new(ChangeKind::LayerSettingsUpdated)
                    .in_scene(*scene)
                    .in_layer(*layer)]
            }
            Self::SetTileProperties { tile, .. } => {
                vec![ChangeEvent::new(ChangeKind::TilePropertiesUpdated)
                    .at_field(format!("tile:{tile}"))]
            }
            Self::SetSceneCamera { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneCameraUpdated).in_scene(*scene)]
            }
            Self::SetAudioSettings { .. } => {
                vec![ChangeEvent::new(ChangeKind::AudioSettingsUpdated)]
            }
            Self::SetSceneMusic { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::SceneMusicUpdated).in_scene(*scene)]
            }
            Self::SetRunnerChunks { .. } => Vec::new(),
            Self::SetShooterWaves { .. } => Vec::new(),
            Self::SetDifficulty { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("difficulty")]
            }
            Self::SetEnemyAi { entity, .. } => {
                let mut event = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .at_field("enemyAi");
                if let Ok((si, _)) = locate_entity(after, *entity) {
                    event = event.in_scene(after.scenes[si].id);
                }
                vec![event]
            }
            Self::SetAiWaypoints { entity, .. } => {
                let mut event = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .at_field("enemyAi.waypoints");
                if let Ok((si, _)) = locate_entity(after, *entity) {
                    event = event.in_scene(after.scenes[si].id);
                }
                vec![event]
            }
            Self::SetParticleEmitter { entity, .. } => {
                let mut event = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .at_field("particleEmitter");
                if let Ok((si, _)) = locate_entity(after, *entity) {
                    event = event.in_scene(after.scenes[si].id);
                }
                vec![event]
            }
            Self::SetSceneWeather { scene, .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet)
                    .in_scene(*scene)
                    .at_field("weather")]
            }
            Self::SetNpc { entity, .. } => {
                let mut event = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .at_field("npc");
                if let Ok((si, _)) = locate_entity(after, *entity) {
                    event = event.in_scene(after.scenes[si].id);
                }
                vec![event]
            }
            Self::SetPersistence { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("persistence")]
            }
            Self::SetLevelMap { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("levelMap")]
            }
            Self::SetAgentMemory { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("agentMemory")]
            }
            Self::SetMobileSettings { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("mobile")]
            }
            Self::SetTouchControls { .. } => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("touchControls")]
            }
            Self::SetStrings { .. } | Self::ExtractStrings => {
                vec![ChangeEvent::new(ChangeKind::FieldSet).at_field("strings")]
            }
            Self::AddDialogue { dialogue } => {
                vec![ChangeEvent::new(ChangeKind::DialogueAdded).on_dialogue(dialogue.id)]
            }
            Self::RemoveDialogue { dialogue, .. } => {
                vec![ChangeEvent::new(ChangeKind::DialogueRemoved).on_dialogue(dialogue.id)]
            }
            Self::SetDialogue { dialogue } => {
                vec![ChangeEvent::new(ChangeKind::DialogueUpdated).on_dialogue(dialogue.id)]
            }
            Self::AddQuest { quest } => {
                vec![ChangeEvent::new(ChangeKind::QuestAdded).on_quest(quest.id)]
            }
            Self::RemoveQuest { quest, .. } => {
                vec![ChangeEvent::new(ChangeKind::QuestRemoved).on_quest(quest.id)]
            }
            Self::SetQuest { quest } => {
                vec![ChangeEvent::new(ChangeKind::QuestUpdated).on_quest(quest.id)]
            }
            Self::AddItem { item } => {
                vec![ChangeEvent::new(ChangeKind::ItemAdded).on_item(item.id)]
            }
            Self::RemoveItem { item, .. } => {
                vec![ChangeEvent::new(ChangeKind::ItemRemoved).on_item(item.id)]
            }
            Self::SetItem { item } => {
                vec![ChangeEvent::new(ChangeKind::ItemUpdated).on_item(item.id)]
            }
            Self::SetBossPattern { entity, .. } => {
                let mut event = ChangeEvent::new(ChangeKind::FieldSet)
                    .on_entity(*entity)
                    .at_field("bossPattern.phases");
                if let Ok((si, _)) = locate_entity(after, *entity) {
                    event = event.in_scene(after.scenes[si].id);
                }
                vec![event]
            }
            Self::AddUiScreen { screen } => {
                vec![ChangeEvent::new(ChangeKind::UiScreenAdded).on_ui_screen(screen.id)]
            }
            Self::RemoveUiScreen { screen, .. } => {
                vec![ChangeEvent::new(ChangeKind::UiScreenRemoved).on_ui_screen(screen.id)]
            }
            Self::SetUiScreen { screen } => {
                vec![ChangeEvent::new(ChangeKind::UiScreenUpdated).on_ui_screen(screen.id)]
            }
            Self::SetVariable { variable } => {
                let existed = before.variables.iter().any(|item| item.id == variable.id);
                vec![ChangeEvent::new(if existed {
                    ChangeKind::VariableUpdated
                } else {
                    ChangeKind::VariableAdded
                })
                .on_variable(variable.id)]
            }
            Self::RemoveVariable { variable, .. } => {
                vec![ChangeEvent::new(ChangeKind::VariableRemoved).on_variable(variable.id)]
            }
        }
    }
}

/// Re-export convenience: a scene builder used by tests and bridge defaults.
pub fn new_scene_with_id(id: Id, name: impl Into<String>) -> Scene {
    Scene::new(id, name)
}

fn extract_project_strings(project: &Project) -> Vec<LocaleEntry> {
    let mut extracted: BTreeMap<String, LocaleEntry> = BTreeMap::new();
    let mut push = |key: String, fa: &str, en: &str| {
        if fa.trim().is_empty() && en.trim().is_empty() {
            return;
        }
        extracted.insert(
            key.clone(),
            LocaleEntry {
                key,
                fa: fa.to_string(),
                en: en.to_string(),
            },
        );
    };
    for screen in &project.ui_screens {
        for widget in &screen.widgets {
            let fa = widget.text.clone();
            let en = widget
                .text_en
                .clone()
                .unwrap_or_else(|| widget.text.clone());
            push(
                format!("ui.{}.{}", screen.id.raw(), widget.id.raw()),
                &fa,
                &en,
            );
        }
    }
    for dialogue in &project.dialogues {
        for node in &dialogue.nodes {
            push(
                format!("dialogue.{}.node.{}", dialogue.id.raw(), node.id.raw()),
                &node.text_fa,
                &node.text_en,
            );
            for choice in &node.choices {
                push(
                    format!("dialogue.{}.choice.{}", dialogue.id.raw(), choice.id.raw()),
                    &choice.text_fa,
                    &choice.text_en,
                );
            }
        }
    }
    for quest in &project.quests {
        push(
            format!("quest.{}.name", quest.id.raw()),
            &quest.name_fa,
            &quest.name_en,
        );
        for (index, step) in quest.steps.iter().enumerate() {
            push(
                format!("quest.{}.step.{}", quest.id.raw(), index + 1),
                &step.text_fa,
                &step.text_en,
            );
        }
    }
    for item in &project.items {
        push(
            format!("item.{}.name", item.id.raw()),
            &item.name_fa,
            &item.name_en,
        );
        push(
            format!("item.{}.desc", item.id.raw()),
            &item.description_fa,
            &item.description_en,
        );
    }
    for scene in &project.scenes {
        for entity in &scene.entities {
            for component in &entity.components {
                if let Component::Npc(npc) = component {
                    push(
                        format!("npc.{}.prompt", entity.id.raw()),
                        &npc.prompt_fa,
                        &npc.prompt_en,
                    );
                }
            }
        }
    }
    // Keep existing user edits; fill empty sides and add newly discovered keys.
    let mut merged: BTreeMap<String, LocaleEntry> = project
        .strings
        .iter()
        .map(|entry| (entry.key.clone(), entry.clone()))
        .collect();
    for (key, found) in extracted {
        match merged.get_mut(&key) {
            Some(existing) => {
                if existing.fa.trim().is_empty() {
                    existing.fa = found.fa;
                }
                if existing.en.trim().is_empty() {
                    existing.en = found.en;
                }
            }
            None => {
                merged.insert(key, found);
            }
        }
    }
    merged.into_values().collect()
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
            frames: 1,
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
    fn paint_tiles_and_fill_tiles_inverse_restore_exact_state() {
        let project = crate::starter_project("Tiles");
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let before = serialize_project(&project).unwrap();
        let mut after = project.clone();
        let paint = Command::PaintTiles {
            scene,
            layer,
            cells: vec![
                TileCell {
                    x: 1,
                    y: 1,
                    tile: 1,
                },
                TileCell {
                    x: 2,
                    y: 1,
                    tile: 1,
                },
                TileCell {
                    x: 1,
                    y: 2,
                    tile: 1,
                },
            ],
        };
        paint.apply(&mut after).unwrap();
        assert_eq!(after.scenes[0].layers[0].get_tile(1, 1), 1);
        assert_eq!(after.scenes[0].layers[0].chunks.len(), 1);
        let undo = paint.inverse(&project, &after).unwrap();
        let mut restored = after.clone();
        undo.apply(&mut restored).unwrap();
        assert_eq!(serialize_project(&restored).unwrap(), before);

        let fill = Command::FillTiles {
            scene,
            layer,
            start_x: 0,
            start_y: 0,
            tile: 2,
        };
        let mut filled = project.clone();
        fill.apply(&mut filled).unwrap();
        assert_eq!(filled.scenes[0].layers[0].get_tile(0, 0), 2);
        assert_eq!(filled.scenes[0].layers[0].get_tile(29, 16), 2);
        assert_eq!(filled.scenes[0].layers[0].get_tile(1, 1), 2);
        let fill_undo = fill.inverse(&project, &filled).unwrap();
        let mut restored = filled.clone();
        fill_undo.apply(&mut restored).unwrap();
        assert_eq!(serialize_project(&restored).unwrap(), before);
        assert_eq!(fill.requires(&filled), Err(CommandError::NoChange));
    }

    #[test]
    fn paint_100_tile_stroke_is_within_budget() {
        let mut project = crate::starter_project("Perf");
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let cells: Vec<TileCell> = (0..100)
            .map(|i| TileCell {
                x: i % 30,
                y: i / 30,
                tile: 1,
            })
            .collect();
        let command = Command::PaintTiles {
            scene,
            layer,
            cells,
        };
        let started = std::time::Instant::now();
        command.requires(&project).unwrap();
        command.apply(&mut project).unwrap();
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        assert!(
            elapsed_ms <= 16.0,
            "100-tile stroke took {elapsed_ms:.2} ms (budget 16 ms)"
        );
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
    #[test]
    fn layer_settings_and_tile_properties_commands_undo_and_redo_exactly() {
        let project = crate::starter_project("Tilemap");
        let before = serialize_project(&project).unwrap();
        let scene = project.scenes[0].id;
        let layer = project.scenes[0].layers[0].id;
        let mut bus = crate::CommandBus::new(project).unwrap();
        bus.execute_one(
            Actor::User,
            Command::SetLayerSettings {
                scene,
                layer,
                opacity: 0.62,
                locked: true,
                parallax_x: 0.35,
                parallax_y: 0.8,
                autotile: AutotileMode::Blob47,
            },
        )
        .unwrap();
        bus.execute_one(
            Actor::User,
            Command::SetTileProperties {
                tile: 1,
                properties: Some(TileProperties {
                    solid: true,
                    one_way: false,
                    slope: pixia_ir::SlopeKind::None,
                    hazard: false,
                    trigger: false,
                    ladder: true,
                    ice: true,
                    conveyor: 90.0,
                    spring: false,
                    spring_power: 520.0,
                    water: false,
                }),
            },
        )
        .unwrap();
        assert_eq!(bus.project().scenes[0].layers[0].opacity, 0.62);
        assert!(bus.project().scenes[0].layers[0].locked);
        assert_eq!(
            bus.project().scenes[0].layers[0].autotile,
            AutotileMode::Blob47
        );
        assert_eq!(bus.project().tile_properties.len(), 1);
        let after = serialize_project(bus.project()).unwrap();
        assert!(bus.undo().unwrap().is_some());
        assert!(bus.undo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), before);
        assert!(bus.redo().unwrap().is_some());
        assert!(bus.redo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), after);
    }

    #[test]
    fn paint_500x500_map_stroke_stays_within_frame_budget() {
        let mut project = crate::starter_project("Big Map");
        let scene = project.scenes[0].id;
        project
            .scenes
            .iter_mut()
            .find(|item| item.id == scene)
            .unwrap()
            .size = pixia_ir::Size {
            width: 16_000,
            height: 16_000,
        };
        project.validate().unwrap();
        let layer = project.scenes[0].layers[0].id;
        let mut cells = Vec::with_capacity(100);
        for i in 0..10 {
            for j in 0..10 {
                cells.push(TileCell {
                    x: 250 + i,
                    y: 250 + j,
                    tile: 1,
                });
            }
        }
        let command = Command::PaintTiles {
            scene,
            layer,
            cells,
        };
        let started = std::time::Instant::now();
        command.requires(&project).unwrap();
        command.apply(&mut project).unwrap();
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        assert!(
            elapsed_ms <= 16.0,
            "100-tile stroke on 500x500 map took {elapsed_ms:.2} ms (budget 16 ms)"
        );
        let tile_layer = &project.scenes[0].layers[0];
        assert_eq!(tile_layer.get_tile(255, 255), 1);
        assert_eq!(tile_layer.get_tile(250, 250), 1);
    }
    #[test]
    fn scene_camera_command_undoes_and_redo_exactly() {
        let project = crate::starter_project("Camera");
        let before = serialize_project(&project).unwrap();
        let scene = project.scenes[0].id;
        let camera = CameraSettings {
            stiffness: 4.5,
            lookahead: 120.0,
            zoom: 1.25,
            pixel_perfect: false,
            zoom_zones: vec![pixia_ir::ZoomZone {
                x: 100.0,
                y: 0.0,
                width: 200.0,
                height: 300.0,
                zoom: 1.5,
            }],
            ..CameraSettings::default()
        };
        let mut bus = crate::CommandBus::new(project).unwrap();
        bus.execute_one(
            Actor::User,
            Command::SetSceneCamera {
                scene,
                camera: camera.clone(),
            },
        )
        .unwrap();
        assert_eq!(bus.project().scenes[0].camera, camera);
        assert_eq!(bus.project().scenes[0].camera.zoom_zones.len(), 1);
        let after = serialize_project(bus.project()).unwrap();
        assert!(bus.undo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), before);
        assert!(bus.redo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), after);
    }
}
