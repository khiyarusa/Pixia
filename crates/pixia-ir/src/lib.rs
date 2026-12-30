//! Pixia IR — the single typed, versioned source of truth for a project.
//!
//! Contract (docs/01, docs/03, docs/09):
//! - All mutation happens through the Command Bus; views never edit IR in place.
//! - Every node has a stable [`Id`] allocated by Rust; names are display data.
//! - Serialization is deterministic: same project ⇒ byte-identical JSON.
//! - Validation returns typed errors, never panics, and never mutates input.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

mod types;
pub use types::*;

/// Version of the serialized project schema. Bump with every schema change.
pub const SCHEMA_VERSION: u32 = 19;

/// Version of the typed scripting game API baked into projects (stage 19).
pub const GAME_API_VERSION: u32 = 1;

fn default_game_api_version() -> u32 {
    GAME_API_VERSION
}

/// Version of the typed Tauri bridge message schema (docs/01, stage 01).
pub const BRIDGE_SCHEMA_VERSION: u32 = 1;

/// Typed IR validation errors. User data must never cause a panic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("unsupported schema version {found} (expected {expected})")]
    UnsupportedSchema { found: u32, expected: u32 },
    #[error("project name must not be empty")]
    EmptyProjectName,
    #[error("id {0} is invalid (ids start at 1)")]
    InvalidId(Id),
    #[error("duplicate id {0}")]
    DuplicateId(Id),
    #[error("next_id {next_id} must be greater than every allocated id ({max_id})")]
    NextIdTooSmall { next_id: u64, max_id: u64 },
    #[error("{kind} {id} has an empty name")]
    EmptyName { kind: &'static str, id: Id },
    #[error("duplicate asset name '{0}'")]
    DuplicateAssetName(String),
    #[error("duplicate variable name '{name}' in scope {scope}")]
    DuplicateVariableName { scope: String, name: String },
    #[error("asset {id} has an empty {field}")]
    EmptyAssetField { id: Id, field: &'static str },
    #[error("entity {entity} references missing asset {asset}")]
    DanglingAssetRef { entity: Id, asset: Id },
    #[error("entity {entity} references missing variable {variable}")]
    DanglingVariableRef { entity: Id, variable: Id },
    #[error("variable {variable} references missing scene {scene}")]
    DanglingSceneRef { variable: Id, scene: Id },
    #[error("entity {0} is missing its required Transform component")]
    MissingTransform(Id),
    #[error("entity {entity} has more than one {kind} component")]
    DuplicateComponent { entity: Id, kind: ComponentKind },
    #[error("entity {0} components are not in canonical kind order")]
    NonCanonicalComponentOrder(Id),
    #[error("scene {scene} layer {layer} has invalid tile data: {reason}")]
    InvalidTilemap {
        scene: Id,
        layer: Id,
        reason: String,
    },
    #[error("entity {entity} has an invalid {path}: {reason}")]
    InvalidComponent {
        entity: Id,
        path: String,
        reason: String,
    },
    #[error("behaviour {behaviour} card {card}: {reason}")]
    InvalidBehaviour {
        behaviour: Id,
        card: usize,
        reason: String,
    },
    #[error("animation {animation} is invalid: {reason}")]
    InvalidAnimation { animation: Id, reason: String },
    #[error("state machine {machine} is invalid: {reason}")]
    InvalidStateMachine { machine: Id, reason: String },
    #[error("scene {scene} camera is invalid: {reason}")]
    InvalidCamera { scene: Id, reason: String },
    #[error("scene {scene} rooms are invalid: {reason}")]
    InvalidRooms { scene: Id, reason: String },
    #[error("runner chunk {chunk} is invalid: {reason}")]
    InvalidRunnerChunk { chunk: Id, reason: String },
    #[error("shooter config is invalid: {reason}")]
    InvalidShooter { reason: String },
    #[error("audio settings are invalid: {reason}")]
    InvalidAudio { reason: String },
    #[error("UI screen {screen} is invalid: {reason}")]
    InvalidUiScreen { screen: Id, reason: String },
    #[error("unsupported game API version {found} (expected {expected})")]
    UnsupportedGameApiVersion { found: u32, expected: u32 },
    #[error("behaviour {behaviour} script is invalid: {reason}")]
    InvalidScript { behaviour: Id, reason: String },
    #[error("dialogue {dialogue} is invalid: {reason}")]
    InvalidDialogue { dialogue: Id, reason: String },
    #[error("quest {quest} is invalid: {reason}")]
    InvalidQuest { quest: Id, reason: String },
    #[error("item {item} is invalid: {reason}")]
    InvalidItem { item: Id, reason: String },
    #[error("persistence settings are invalid: {reason}")]
    InvalidPersistence { reason: String },
    #[error("level map is invalid: {reason}")]
    InvalidLevelMap { reason: String },
}

/// Project root: versioned IR with scenes, assets and variables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub schema_version: u32,
    pub pixia_version: String,
    /// Version of the direct-code game API the project targets (stage 19).
    #[serde(default = "default_game_api_version")]
    pub game_api_version: u32,
    pub name: String,
    pub next_id: u64,
    pub scenes: Vec<Scene>,
    pub assets: Vec<Asset>,
    pub variables: Vec<Variable>,
    #[serde(default)]
    pub behaviours: Vec<Behaviour>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<Animation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub state_machines: Vec<StateMachine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tile_properties: Vec<TilePropertiesEntry>,
    #[serde(default, skip_serializing_if = "AudioSettings::is_default")]
    pub audio: AudioSettings,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ui_screens: Vec<UiScreen>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runner_chunks: Vec<RunnerChunk>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shooter_waves: Vec<ShooterWave>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shooter_boss: Option<ShooterBoss>,
    /// Global template difficulty multiplier (stage 25, 0.25..=3.0).
    #[serde(
        default = "default_difficulty",
        skip_serializing_if = "is_default_difficulty"
    )]
    pub difficulty: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogues: Vec<Dialogue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quests: Vec<Quest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<ItemDef>,
    #[serde(default, skip_serializing_if = "PersistenceSettings::is_default")]
    pub persistence: PersistenceSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_map: Option<LevelMap>,
    /// Phone export settings (stage 41).
    #[serde(default, skip_serializing_if = "MobileSettings::is_default")]
    pub mobile: MobileSettings,
    /// Editable on-screen touch controls (stage 41).
    #[serde(
        default = "default_touch_controls",
        skip_serializing_if = "touch_controls_are_default"
    )]
    pub touch_controls: Vec<TouchControl>,
    /// Localization string table (stage 45): key -> fa/en text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strings: Vec<LocaleEntry>,
    /// User-editable local agent memory notes (stage 33).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_memory: Vec<String>,
}

fn is_default_difficulty(value: &f32) -> bool {
    *value == 1.0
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
            pixia_version: env!("CARGO_PKG_VERSION").to_string(),
            game_api_version: GAME_API_VERSION,
            name: name.into(),
            next_id: 1,
            scenes: Vec::new(),
            assets: Vec::new(),
            variables: Vec::new(),
            behaviours: Vec::new(),
            animations: Vec::new(),
            state_machines: Vec::new(),
            tile_properties: Vec::new(),
            audio: AudioSettings::default(),
            ui_screens: Vec::new(),
            runner_chunks: Vec::new(),
            shooter_waves: Vec::new(),
            shooter_boss: None,
            difficulty: 1.0,
            dialogues: Vec::new(),
            quests: Vec::new(),
            items: Vec::new(),
            persistence: PersistenceSettings::default(),
            level_map: None,
            mobile: MobileSettings::default(),
            touch_controls: default_touch_controls(),
            strings: Vec::new(),
            agent_memory: Vec::new(),
        }
    }

    /// Allocates a fresh id. Ids are never reused within a project.
    pub fn allocate_id(&mut self) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        id
    }

    /// Validates referential integrity and invariants.
    ///
    /// Requires: none.
    /// Ensures: `Ok(())` iff the project is safe to compile or export;
    /// never panics on malformed user data.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ValidationError::UnsupportedSchema {
                found: self.schema_version,
                expected: SCHEMA_VERSION,
            });
        }
        if self.game_api_version != GAME_API_VERSION {
            return Err(ValidationError::UnsupportedGameApiVersion {
                found: self.game_api_version,
                expected: GAME_API_VERSION,
            });
        }
        if self.name.trim().is_empty() {
            return Err(ValidationError::EmptyProjectName);
        }
        if !self.difficulty.is_finite() || !(0.25..=3.0).contains(&self.difficulty) {
            return Err(ValidationError::InvalidComponent {
                entity: Id(0),
                path: "difficulty".to_string(),
                reason: "global difficulty must be between 0.25 and 3".to_string(),
            });
        }
        let audio = &self.audio;
        let audio_ok = [
            audio.master_volume,
            audio.music_volume,
            audio.sfx_volume,
            audio.ui_volume,
        ]
        .iter()
        .all(|volume| volume.is_finite() && (0.0..=1.0).contains(volume))
            && audio.crossfade.is_finite()
            && (0.0..=5.0).contains(&audio.crossfade)
            && audio.loop_start.is_finite()
            && audio.loop_start >= 0.0
            && audio.loop_end.is_finite()
            && audio.loop_end >= 0.0
            && (audio.loop_end == 0.0 || audio.loop_end > audio.loop_start);
        if !audio_ok {
            return Err(ValidationError::InvalidAudio {
                reason: "volumes must be 0..1, crossfade 0..5, loop end after loop start"
                    .to_string(),
            });
        }

        if self.agent_memory.len() > MAX_AGENT_MEMORY_NOTES {
            return Err(ValidationError::InvalidPersistence {
                reason: "agent memory has too many notes (max 20)".to_string(),
            });
        }
        for note in &self.agent_memory {
            if note.chars().count() > MAX_AGENT_MEMORY_CHARS
                || note.chars().any(|ch| ch.is_control())
            {
                return Err(ValidationError::InvalidPersistence {
                    reason: "agent memory note is too long or has control characters".to_string(),
                });
            }
        }
        let mut seen_ids = BTreeSet::new();
        let mut max_id = 0_u64;
        let mut scene_ids = BTreeSet::new();
        let mut asset_ids = BTreeSet::new();
        let mut variable_ids = BTreeSet::new();

        fn register(
            id: Id,
            seen: &mut BTreeSet<Id>,
            max_id: &mut u64,
        ) -> Result<(), ValidationError> {
            if id.is_zero() {
                return Err(ValidationError::InvalidId(id));
            }
            if !seen.insert(id) {
                return Err(ValidationError::DuplicateId(id));
            }
            *max_id = (*max_id).max(id.raw());
            Ok(())
        }

        for scene in &self.scenes {
            register(scene.id, &mut seen_ids, &mut max_id)?;
            scene_ids.insert(scene.id);
            let cam = &scene.camera;
            let camera_ok = cam.stiffness.is_finite()
                && (0.1..=30.0).contains(&cam.stiffness)
                && cam.lookahead.is_finite()
                && (0.0..=500.0).contains(&cam.lookahead)
                && cam.deadzone_x.is_finite()
                && (0.0..=0.5).contains(&cam.deadzone_x)
                && cam.deadzone_y.is_finite()
                && (0.0..=0.5).contains(&cam.deadzone_y)
                && cam.zoom.is_finite()
                && (0.25..=4.0).contains(&cam.zoom)
                && cam.shake_decay.is_finite()
                && (0.0..=10.0).contains(&cam.shake_decay);
            if !camera_ok {
                return Err(ValidationError::InvalidCamera {
                    scene: scene.id,
                    reason:
                        "camera stiffness/lookahead/deadzone/zoom/shake values are out of range"
                            .to_string(),
                });
            }
            if cam.zoom_zones.len() > 64 {
                return Err(ValidationError::InvalidCamera {
                    scene: scene.id,
                    reason: "at most 64 zoom zones are allowed".to_string(),
                });
            }
            for zone in &cam.zoom_zones {
                if !zone.x.is_finite()
                    || !zone.y.is_finite()
                    || !zone.width.is_finite()
                    || !zone.height.is_finite()
                    || zone.width <= 0.0
                    || zone.height <= 0.0
                {
                    return Err(ValidationError::InvalidCamera {
                        scene: scene.id,
                        reason: "zoom zone bounds must be finite with positive size".to_string(),
                    });
                }
                if !zone.zoom.is_finite() || !(0.25..=4.0).contains(&zone.zoom) {
                    return Err(ValidationError::InvalidCamera {
                        scene: scene.id,
                        reason: "zoom zone zoom must be between 0.25 and 4".to_string(),
                    });
                }
            }
            let grid_movers = scene
                .entities
                .iter()
                .filter(|entity| {
                    entity
                        .components
                        .iter()
                        .any(|component| matches!(component, Component::GridMotor(_)))
                })
                .count();
            if grid_movers > 1 {
                return Err(ValidationError::InvalidComponent {
                    entity: scene.entities[0].id,
                    path: "gridMotor".to_string(),
                    reason: "a puzzle scene can only have one grid actor".to_string(),
                });
            }
            if let Some(weather) = &scene.weather {
                if !weather.intensity.is_finite() || !(0.0..=1.0).contains(&weather.intensity) {
                    return Err(ValidationError::InvalidComponent {
                        entity: Id(0),
                        path: "weather.intensity".to_string(),
                        reason: "weather intensity must be between 0 and 1".to_string(),
                    });
                }
                if !weather.wind.is_finite() || weather.wind.abs() > 500.0 {
                    return Err(ValidationError::InvalidComponent {
                        entity: Id(0),
                        path: "weather.wind".to_string(),
                        reason: "weather wind must be between -500 and 500".to_string(),
                    });
                }
            }
            if scene.rooms.len() > 64 {
                return Err(ValidationError::InvalidRooms {
                    scene: scene.id,
                    reason: "at most 64 rooms are allowed".to_string(),
                });
            }
            for room in &scene.rooms {
                if room.name.trim().is_empty() || room.name.len() > 60 {
                    return Err(ValidationError::InvalidRooms {
                        scene: scene.id,
                        reason: "room name must not be empty or too long".to_string(),
                    });
                }
                if !room.x.is_finite()
                    || !room.y.is_finite()
                    || !room.width.is_finite()
                    || !room.height.is_finite()
                    || room.width <= 0.0
                    || room.height <= 0.0
                {
                    return Err(ValidationError::InvalidRooms {
                        scene: scene.id,
                        reason: "room bounds must be finite with positive size".to_string(),
                    });
                }
                if room.x < 0.0
                    || room.y < 0.0
                    || room.x + room.width > scene.size.width as f32 + 0.01
                    || room.y + room.height > scene.size.height as f32 + 0.01
                {
                    return Err(ValidationError::InvalidRooms {
                        scene: scene.id,
                        reason: "room bounds must stay inside the scene".to_string(),
                    });
                }
            }
            for (i, a) in scene.rooms.iter().enumerate() {
                for b in scene.rooms.iter().skip(i + 1) {
                    let overlap = a.x < b.x + b.width - 0.01
                        && a.x + a.width > b.x + 0.01
                        && a.y < b.y + b.height - 0.01
                        && a.y + a.height > b.y + 0.01;
                    if overlap {
                        return Err(ValidationError::InvalidRooms {
                            scene: scene.id,
                            reason: "rooms must not overlap".to_string(),
                        });
                    }
                }
            }
            for layer in &scene.layers {
                register(layer.id, &mut seen_ids, &mut max_id)?;
            }
        }
        let mut entity_ids = BTreeSet::new();
        for entity in self.scenes.iter().flat_map(|s| s.entities.iter()) {
            register(entity.id, &mut seen_ids, &mut max_id)?;
            entity_ids.insert(entity.id);
        }
        for behaviour in &self.behaviours {
            register(behaviour.id, &mut seen_ids, &mut max_id)?;
        }
        for animation in &self.animations {
            register(animation.id, &mut seen_ids, &mut max_id)?;
        }
        for machine in &self.state_machines {
            register(machine.id, &mut seen_ids, &mut max_id)?;
        }
        for asset in &self.assets {
            register(asset.id, &mut seen_ids, &mut max_id)?;
            asset_ids.insert(asset.id);
        }
        let music_ids: BTreeSet<Id> = self
            .assets
            .iter()
            .filter(|asset| asset.kind == AssetKind::Music)
            .map(|asset| asset.id)
            .collect();
        let sprite_ids: BTreeSet<Id> = self
            .assets
            .iter()
            .filter(|asset| asset.kind == AssetKind::Sprite)
            .map(|asset| asset.id)
            .collect();
        let numeric_variables: BTreeSet<Id> = self
            .variables
            .iter()
            .filter(|variable| matches!(variable.value, VariableValue::Number(_)))
            .map(|variable| variable.id)
            .collect();
        for scene in &self.scenes {
            if let Some(music) = scene.music {
                if !music_ids.contains(&music) {
                    return Err(ValidationError::InvalidAudio {
                        reason: format!(
                            "scene {} music asset {music} does not exist or is not a Music asset",
                            scene.id
                        ),
                    });
                }
            }
        }
        for variable in &self.variables {
            register(variable.id, &mut seen_ids, &mut max_id)?;
            variable_ids.insert(variable.id);
        }
        let mut dialogue_ids = BTreeSet::new();
        for dialogue in &self.dialogues {
            register(dialogue.id, &mut seen_ids, &mut max_id)?;
            dialogue_ids.insert(dialogue.id);
            for node in &dialogue.nodes {
                register(node.id, &mut seen_ids, &mut max_id)?;
                for choice in &node.choices {
                    register(choice.id, &mut seen_ids, &mut max_id)?;
                }
            }
        }
        let mut quest_ids = BTreeSet::new();
        for quest in &self.quests {
            register(quest.id, &mut seen_ids, &mut max_id)?;
            quest_ids.insert(quest.id);
        }
        let mut item_ids = BTreeSet::new();
        for item in &self.items {
            register(item.id, &mut seen_ids, &mut max_id)?;
            item_ids.insert(item.id);
        }
        let mut ui_screen_ids = BTreeSet::new();
        for screen in &self.ui_screens {
            register(screen.id, &mut seen_ids, &mut max_id)?;
            ui_screen_ids.insert(screen.id);
            for widget in &screen.widgets {
                register(widget.id, &mut seen_ids, &mut max_id)?;
            }
        }
        if self.shooter_waves.len() > 8 {
            return Err(ValidationError::InvalidShooter {
                reason: "at most 8 shooter waves are allowed".to_string(),
            });
        }
        let shooter_fail = |reason: &str| ValidationError::InvalidShooter {
            reason: reason.to_string(),
        };
        for (index, wave) in self.shooter_waves.iter().enumerate() {
            if wave.name.trim().is_empty() || wave.name.len() > 60 {
                return Err(shooter_fail(&format!(
                    "wave {} name must not be empty or too long",
                    index + 1
                )));
            }
            if !(1..=40).contains(&wave.enemies) {
                return Err(shooter_fail(&format!(
                    "wave {} enemies must be between 1 and 40",
                    index + 1
                )));
            }
            if !(1..=600).contains(&wave.interval_ticks) {
                return Err(shooter_fail(&format!(
                    "wave {} intervalTicks must be between 1 and 600",
                    index + 1
                )));
            }
            if !wave.enemy_hp.is_finite() || !(0.5..=500.0).contains(&wave.enemy_hp) {
                return Err(shooter_fail(&format!(
                    "wave {} enemyHp must be between 0.5 and 500",
                    index + 1
                )));
            }
            if !wave.enemy_speed.is_finite() || !(0.0..=600.0).contains(&wave.enemy_speed) {
                return Err(shooter_fail(&format!(
                    "wave {} enemySpeed must be between 0 and 600",
                    index + 1
                )));
            }
            if !(1..=600).contains(&wave.enemy_fire_ticks) {
                return Err(shooter_fail(&format!(
                    "wave {} enemyFireTicks must be between 1 and 600",
                    index + 1
                )));
            }
            if wave.pickups > 8 {
                return Err(shooter_fail(&format!(
                    "wave {} allows at most 8 pickups",
                    index + 1
                )));
            }
        }
        if let Some(boss) = &self.shooter_boss {
            if !boss.hp.is_finite() || !(1.0..=5000.0).contains(&boss.hp) {
                return Err(shooter_fail("boss hp must be between 1 and 5000"));
            }
            if !boss.speed.is_finite() || !(0.0..=600.0).contains(&boss.speed) {
                return Err(shooter_fail("boss speed must be between 0 and 600"));
            }
            if !boss.phase2_at.is_finite() || !(0.05..=0.95).contains(&boss.phase2_at) {
                return Err(shooter_fail("boss phase2At must be between 0.05 and 0.95"));
            }
            if !(1..=600).contains(&boss.fire_interval) {
                return Err(shooter_fail("boss fireInterval must be between 1 and 600"));
            }
            if !boss.bullet_speed.is_finite() || !(1.0..=2000.0).contains(&boss.bullet_speed) {
                return Err(shooter_fail("boss bulletSpeed must be between 1 and 2000"));
            }
        }
        if !self.shooter_waves.is_empty()
            && !self.scenes.iter().any(|scene| {
                scene.entities.iter().any(|entity| {
                    entity.components.iter().any(|component| {
                        matches!(component, Component::Tag(tag) if tag.tags.iter().any(|name| name == "shooterPlayer"))
                    })
                })
            })
        {
            return Err(shooter_fail(
                "an arena shooter needs a scene entity tagged shooterPlayer",
            ));
        }
        if self.runner_chunks.len() > 64 {
            return Err(ValidationError::InvalidRunnerChunk {
                chunk: Id(0),
                reason: "at most 64 runner chunks are allowed".to_string(),
            });
        }
        for chunk in &self.runner_chunks {
            register(chunk.id, &mut seen_ids, &mut max_id)?;
            let fail = |reason: &str| ValidationError::InvalidRunnerChunk {
                chunk: chunk.id,
                reason: reason.to_string(),
            };
            if chunk.name.trim().is_empty() || chunk.name.len() > 60 {
                return Err(fail("name must not be empty or too long"));
            }
            if !(12..=40).contains(&chunk.width_tiles) {
                return Err(fail("widthTiles must be between 12 and 40"));
            }
            if !chunk.difficulty.is_finite() || !(0.0..=1.0).contains(&chunk.difficulty) {
                return Err(fail("difficulty must be between 0 and 1"));
            }
            if chunk.gap_start < 3 {
                return Err(fail("gapStart must leave at least 3 tiles of run-up"));
            }
            if chunk.gap_tiles > RUNNER_MAX_GAP_TILES {
                return Err(fail("gapTiles exceeds the runner jump reach"));
            }
            if chunk.gap_start + chunk.gap_tiles + 3 > chunk.width_tiles {
                return Err(fail("gap must leave at least 3 tiles of landing room"));
            }
            if chunk.obstacle_height > RUNNER_MAX_JUMP_TILES {
                return Err(fail("obstacleHeight exceeds the runner jump reach"));
            }
            if (chunk.obstacle_height == 0) != (chunk.obstacle_tile == 0) {
                return Err(fail("obstacleTile and obstacleHeight must be set together"));
            }
            if chunk.obstacle_tile > 0 && chunk.obstacle_tile + 1 >= chunk.width_tiles {
                return Err(fail("obstacleTile must stay inside the chunk"));
            }
            if chunk.slide_tile > 0 && chunk.slide_tile + 2 >= chunk.width_tiles {
                return Err(fail("slideTile must leave room for the 2-tile bar"));
            }
            if chunk.slide_tile > 0 && !(1..=2).contains(&chunk.slide_clearance) {
                return Err(fail("slideClearance must be 1 or 2 tiles"));
            }
            let in_gap = |tile: u32| {
                chunk.gap_tiles > 0
                    && tile >= chunk.gap_start
                    && tile < chunk.gap_start + chunk.gap_tiles
            };
            if chunk.obstacle_tile > 0 {
                if in_gap(chunk.obstacle_tile) {
                    return Err(fail("obstacle must not sit inside a gap"));
                }
                if chunk.gap_tiles > 0
                    && chunk.obstacle_tile + 1 >= chunk.gap_start
                    && chunk.obstacle_tile <= chunk.gap_start + chunk.gap_tiles
                {
                    return Err(fail("obstacle must be at least 1 tile away from a gap"));
                }
            }
            if chunk.slide_tile > 0 {
                if in_gap(chunk.slide_tile) || in_gap(chunk.slide_tile + 1) {
                    return Err(fail("slide bar must not sit inside a gap"));
                }
                if chunk.obstacle_tile > 0 && chunk.obstacle_tile.abs_diff(chunk.slide_tile) < 3 {
                    return Err(fail(
                        "obstacle and slide bar must be at least 3 tiles apart",
                    ));
                }
            }
            if chunk.coins > 3 {
                return Err(fail("coins must be at most 3"));
            }
        }
        if self.next_id <= max_id {
            return Err(ValidationError::NextIdTooSmall {
                next_id: self.next_id,
                max_id,
            });
        }

        // Names and tables.
        let mut asset_names = BTreeSet::new();
        for asset in &self.assets {
            if asset.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "asset",
                    id: asset.id,
                });
            }
            for (field, value) in [
                ("path", asset.path.as_str()),
                ("source", asset.source.as_str()),
                ("licence", asset.licence.as_str()),
            ] {
                if value.trim().is_empty() {
                    return Err(ValidationError::EmptyAssetField {
                        id: asset.id,
                        field,
                    });
                }
            }
            if asset.frames == 0 {
                return Err(ValidationError::InvalidComponent {
                    entity: asset.id,
                    path: "asset.frames".to_string(),
                    reason: "must be at least 1".to_string(),
                });
            }
            if !asset_names.insert(asset.name.clone()) {
                return Err(ValidationError::DuplicateAssetName(asset.name.clone()));
            }
        }

        let mut variable_names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for variable in &self.variables {
            if variable.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "variable",
                    id: variable.id,
                });
            }
            let scope_key = match &variable.scope {
                VariableScope::Global => "global".to_string(),
                VariableScope::Scene { scene } => {
                    if !scene_ids.contains(scene) {
                        return Err(ValidationError::DanglingSceneRef {
                            variable: variable.id,
                            scene: *scene,
                        });
                    }
                    format!("scene:{}", scene.raw())
                }
            };
            if !variable_names
                .entry(scope_key.clone())
                .or_default()
                .insert(variable.name.clone())
            {
                return Err(ValidationError::DuplicateVariableName {
                    scope: scope_key,
                    name: variable.name.clone(),
                });
            }
            match &variable.value {
                VariableValue::Number(n) => {
                    if !n.is_finite() {
                        return Err(ValidationError::InvalidComponent {
                            entity: variable.id,
                            path: format!("variable.{}.value", variable.name),
                            reason: "must be finite".to_string(),
                        });
                    }
                }
                VariableValue::List(items) => {
                    if items.len() > 1000 {
                        return Err(ValidationError::InvalidComponent {
                            entity: variable.id,
                            path: format!("variable.{}.value", variable.name),
                            reason: "list is too long".to_string(),
                        });
                    }
                    if items.iter().any(|item| !item.is_finite()) {
                        return Err(ValidationError::InvalidComponent {
                            entity: variable.id,
                            path: format!("variable.{}.value", variable.name),
                            reason: "list items must be finite".to_string(),
                        });
                    }
                }
                VariableValue::Bool(_) | VariableValue::Text(_) => {}
            }
        }

        if !(1..=5).contains(&self.persistence.save_slots) {
            return Err(ValidationError::InvalidPersistence {
                reason: "saveSlots must be between 1 and 5".to_string(),
            });
        }
        if let Some(level_map) = &self.level_map {
            let fail = |reason: String| ValidationError::InvalidLevelMap { reason };
            if level_map.title_fa.trim().is_empty()
                || level_map.title_fa.chars().count() > 80
                || level_map.title_en.trim().is_empty()
                || level_map.title_en.chars().count() > 80
            {
                return Err(fail(
                    "level map titles must be non-empty and at most 80 chars".to_string(),
                ));
            }
            if level_map.nodes.is_empty() || level_map.nodes.len() > 64 {
                return Err(fail("level map needs between 1 and 64 nodes".to_string()));
            }
            let mut seen_scenes = BTreeSet::new();
            for node in &level_map.nodes {
                if !scene_ids.contains(&node.scene) {
                    return Err(fail(format!(
                        "level map node references missing scene {}",
                        node.scene
                    )));
                }
                if !seen_scenes.insert(node.scene) {
                    return Err(fail(format!(
                        "level map has duplicate scene {}",
                        node.scene
                    )));
                }
                if node.title_fa.trim().is_empty()
                    || node.title_fa.chars().count() > 80
                    || node.title_en.trim().is_empty()
                    || node.title_en.chars().count() > 80
                {
                    return Err(fail(
                        "level map node titles must be non-empty and at most 80 chars".to_string(),
                    ));
                }
                if let Some(variable) = node.unlock_variable {
                    if !numeric_variables.contains(&variable) {
                        return Err(fail(format!(
                            "level map unlock variable {variable} is missing or not numeric"
                        )));
                    }
                }
                if let Some(variable) = node.stars_variable {
                    if !numeric_variables.contains(&variable) {
                        return Err(fail(format!(
                            "level map stars variable {variable} is missing or not numeric"
                        )));
                    }
                }
            }
        }
        if self.mobile.safe_area_inset > 64 {
            return Err(ValidationError::InvalidPersistence {
                reason: "mobile safeAreaInset must be between 0 and 64".to_string(),
            });
        }
        if self.touch_controls.len() > MAX_TOUCH_CONTROLS {
            return Err(ValidationError::InvalidPersistence {
                reason: format!("at most {MAX_TOUCH_CONTROLS} touch controls are allowed"),
            });
        }
        let mut touch_keys = BTreeSet::new();
        for control in &self.touch_controls {
            let key = control.key.trim();
            if key.is_empty()
                || key.len() > 24
                || !key
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
            {
                return Err(ValidationError::InvalidPersistence {
                    reason: "touch control key must be 1-24 letters, digits, '-' or '_'"
                        .to_string(),
                });
            }
            if !touch_keys.insert(key.to_string()) {
                return Err(ValidationError::InvalidPersistence {
                    reason: format!("duplicate touch control key '{key}'"),
                });
            }
            if !control.x.is_finite()
                || !control.y.is_finite()
                || !control.width.is_finite()
                || !control.height.is_finite()
                || !(0.0..=960.0).contains(&control.x)
                || !(0.0..=540.0).contains(&control.y)
                || !(28.0..=260.0).contains(&control.width)
                || !(28.0..=260.0).contains(&control.height)
            {
                return Err(ValidationError::InvalidPersistence {
                    reason: "touch control position/size is out of the 960x540 frame bounds"
                        .to_string(),
                });
            }
            if control.label_fa.chars().count() > 40 || control.label_en.chars().count() > 40 {
                return Err(ValidationError::InvalidPersistence {
                    reason: "touch control labels must be at most 40 chars".to_string(),
                });
            }
            if control.kind == TouchControlKind::Joystick && control.action != TouchAction::Move {
                return Err(ValidationError::InvalidPersistence {
                    reason: "a joystick must feed the Move action".to_string(),
                });
            }
        }
        if self.strings.len() > MAX_LOCALE_ENTRIES {
            return Err(ValidationError::InvalidPersistence {
                reason: format!("at most {MAX_LOCALE_ENTRIES} string table entries are allowed"),
            });
        }
        let mut locale_keys = BTreeSet::new();
        for entry in &self.strings {
            let key = entry.key.trim();
            if key.is_empty()
                || key.chars().count() > MAX_LOCALE_KEY_CHARS
                || !key
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-')
            {
                return Err(ValidationError::InvalidPersistence {
                    reason: "string key must be 1-64 ASCII letters, digits, '.', '_' or '-'"
                        .to_string(),
                });
            }
            if !locale_keys.insert(key.to_string()) {
                return Err(ValidationError::InvalidPersistence {
                    reason: format!("duplicate string table key '{key}'"),
                });
            }
            for (side, text) in [("fa", &entry.fa), ("en", &entry.en)] {
                if text.chars().count() > MAX_LOCALE_TEXT_CHARS
                    || text.chars().any(|ch| ch.is_control() && ch != '\n')
                {
                    return Err(ValidationError::InvalidPersistence {
                        reason: format!(
                            "string '{key}' {side} text is too long or has control characters"
                        ),
                    });
                }
            }
        }
        if self.items.len() > 128 {
            return Err(ValidationError::InvalidItem {
                item: Id(0),
                reason: "at most 128 items are allowed".to_string(),
            });
        }
        let mut item_names = BTreeSet::new();
        for item in &self.items {
            let fail = |reason: String| ValidationError::InvalidItem {
                item: item.id,
                reason,
            };
            if item.name_fa.trim().is_empty() || item.name_fa.chars().count() > 80 {
                return Err(fail(
                    "Persian name must not be empty or too long".to_string(),
                ));
            }
            if item.name_en.trim().is_empty() || item.name_en.chars().count() > 80 {
                return Err(fail(
                    "English name must not be empty or too long".to_string(),
                ));
            }
            if !item_names.insert(item.name_fa.clone()) {
                return Err(fail(format!("duplicate item name '{}'", item.name_fa)));
            }
            if item.description_fa.chars().count() > 400
                || item.description_en.chars().count() > 400
            {
                return Err(fail("description is too long".to_string()));
            }
            if !(1..=999).contains(&item.stack_max) {
                return Err(fail("stackMax must be between 1 and 999".to_string()));
            }
            if let Some(variable) = item.use_variable {
                if !numeric_variables.contains(&variable) {
                    return Err(fail(format!(
                        "useVariable {variable} does not exist or is not numeric"
                    )));
                }
            }
            if !item.use_amount.is_finite() || item.use_amount.abs() > 1_000_000.0 {
                return Err(fail("useAmount must be finite and in range".to_string()));
            }
        }

        if self.quests.len() > 128 {
            return Err(ValidationError::InvalidQuest {
                quest: Id(0),
                reason: "at most 128 quests are allowed".to_string(),
            });
        }
        let mut quest_names = BTreeSet::new();
        for quest in &self.quests {
            let fail = |reason: String| ValidationError::InvalidQuest {
                quest: quest.id,
                reason,
            };
            if quest.name_fa.trim().is_empty() || quest.name_fa.chars().count() > 80 {
                return Err(fail(
                    "Persian name must not be empty or too long".to_string(),
                ));
            }
            if quest.name_en.trim().is_empty() || quest.name_en.chars().count() > 80 {
                return Err(fail(
                    "English name must not be empty or too long".to_string(),
                ));
            }
            if !quest_names.insert(quest.name_fa.clone()) {
                return Err(fail(format!("duplicate quest name '{}'", quest.name_fa)));
            }
            if quest.steps.is_empty() || quest.steps.len() > 16 {
                return Err(fail("quest needs between 1 and 16 steps".to_string()));
            }
            for step in &quest.steps {
                if step.text_fa.trim().is_empty()
                    || step.text_fa.chars().count() > 300
                    || step.text_en.trim().is_empty()
                    || step.text_en.chars().count() > 300
                {
                    return Err(fail(
                        "step labels must be non-empty and at most 300 chars".to_string(),
                    ));
                }
                if !numeric_variables.contains(&step.variable) {
                    return Err(fail(format!(
                        "step variable {} does not exist or is not numeric",
                        step.variable
                    )));
                }
                if !step.target.is_finite() || step.target <= 0.0 || step.target > 1_000_000.0 {
                    return Err(fail(
                        "step target must be positive and in range".to_string(),
                    ));
                }
            }
            if !numeric_variables.contains(&quest.reward_variable) {
                return Err(fail(format!(
                    "reward variable {} does not exist or is not numeric",
                    quest.reward_variable
                )));
            }
            if !quest.reward_amount.is_finite() || quest.reward_amount.abs() > 1_000_000.0 {
                return Err(fail("rewardAmount must be finite and in range".to_string()));
            }
            if let Some(item) = quest.reward_item {
                if !item_ids.contains(&item) {
                    return Err(fail(format!("reward item {item} does not exist")));
                }
                if !(1..=999).contains(&quest.reward_item_count) {
                    return Err(fail(
                        "rewardItemCount must be between 1 and 999".to_string(),
                    ));
                }
            }
        }

        if self.dialogues.len() > 64 {
            return Err(ValidationError::InvalidDialogue {
                dialogue: Id(0),
                reason: "at most 64 dialogues are allowed".to_string(),
            });
        }
        let mut dialogue_names = BTreeSet::new();
        for dialogue in &self.dialogues {
            let fail = |reason: String| ValidationError::InvalidDialogue {
                dialogue: dialogue.id,
                reason,
            };
            if dialogue.name.trim().is_empty() || dialogue.name.chars().count() > 80 {
                return Err(fail("name must not be empty or too long".to_string()));
            }
            if !dialogue_names.insert(dialogue.name.clone()) {
                return Err(fail(format!("duplicate dialogue name '{}'", dialogue.name)));
            }
            if dialogue.nodes.is_empty() || dialogue.nodes.len() > 64 {
                return Err(fail("dialogue needs between 1 and 64 nodes".to_string()));
            }
            let node_ids: BTreeSet<Id> = dialogue.nodes.iter().map(|node| node.id).collect();
            let Some(start) = dialogue.start else {
                return Err(fail("start node is required".to_string()));
            };
            if !node_ids.contains(&start) {
                return Err(fail(format!("start node {start} does not exist")));
            }
            for node in &dialogue.nodes {
                if node.speaker.trim().is_empty() || node.speaker.chars().count() > 80 {
                    return Err(fail(format!(
                        "node {} speaker must not be empty or too long",
                        node.id
                    )));
                }
                if node.text_fa.trim().is_empty()
                    || node.text_fa.chars().count() > 600
                    || node.text_en.trim().is_empty()
                    || node.text_en.chars().count() > 600
                {
                    return Err(fail(format!(
                        "node {} text must be non-empty fa/en and at most 600 chars",
                        node.id
                    )));
                }
                if node.choices.len() > 8 {
                    return Err(fail(format!("node {} allows at most 8 choices", node.id)));
                }
                if node.next.is_some() && !node.choices.is_empty() {
                    return Err(fail(format!(
                        "node {} cannot have both choices and next",
                        node.id
                    )));
                }
                if let Some(next) = node.next {
                    if !node_ids.contains(&next) {
                        return Err(fail(format!(
                            "node {} next target {next} does not exist",
                            node.id
                        )));
                    }
                }
                for choice in &node.choices {
                    if choice.text_fa.trim().is_empty()
                        || choice.text_fa.chars().count() > 300
                        || choice.text_en.trim().is_empty()
                        || choice.text_en.chars().count() > 300
                    {
                        return Err(fail(format!(
                            "choice {} text must be non-empty fa/en and at most 300 chars",
                            choice.id
                        )));
                    }
                    if let Some(next) = choice.next {
                        if !node_ids.contains(&next) {
                            return Err(fail(format!(
                                "choice {} next target {next} does not exist",
                                choice.id
                            )));
                        }
                    }
                    if let Some(condition) = &choice.condition {
                        match condition {
                            DialogueCondition::VariableAtLeast { variable, at_least } => {
                                if !numeric_variables.contains(variable) {
                                    return Err(fail(format!(
                                        "choice {} condition variable {variable} is missing or not numeric",
                                        choice.id
                                    )));
                                }
                                if !at_least.is_finite() || at_least.abs() > 1_000_000.0 {
                                    return Err(fail(format!(
                                        "choice {} condition threshold must be finite",
                                        choice.id
                                    )));
                                }
                            }
                            DialogueCondition::HasItem { item, count } => {
                                if !item_ids.contains(item) {
                                    return Err(fail(format!(
                                        "choice {} condition item {item} does not exist",
                                        choice.id
                                    )));
                                }
                                if !(1..=999).contains(count) {
                                    return Err(fail(format!(
                                        "choice {} condition count must be 1..=999",
                                        choice.id
                                    )));
                                }
                            }
                        }
                    }
                    if choice.effects.len() > 8 {
                        return Err(fail(format!(
                            "choice {} allows at most 8 effects",
                            choice.id
                        )));
                    }
                    for effect in &choice.effects {
                        match effect {
                            DialogueEffect::AddVariable { variable, amount } => {
                                if !numeric_variables.contains(variable) {
                                    return Err(fail(format!(
                                        "choice {} effect variable {variable} is missing or not numeric",
                                        choice.id
                                    )));
                                }
                                if !amount.is_finite() || amount.abs() > 1_000_000.0 {
                                    return Err(fail(format!(
                                        "choice {} effect amount must be finite",
                                        choice.id
                                    )));
                                }
                            }
                            DialogueEffect::SetVariable { variable, value } => {
                                if !numeric_variables.contains(variable) {
                                    return Err(fail(format!(
                                        "choice {} effect variable {variable} is missing or not numeric",
                                        choice.id
                                    )));
                                }
                                if !value.is_finite() || value.abs() > 1_000_000.0 {
                                    return Err(fail(format!(
                                        "choice {} effect value must be finite",
                                        choice.id
                                    )));
                                }
                            }
                            DialogueEffect::GiveItem { item, count } => {
                                if !item_ids.contains(item) {
                                    return Err(fail(format!(
                                        "choice {} effect item {item} does not exist",
                                        choice.id
                                    )));
                                }
                                if !(1..=999).contains(count) {
                                    return Err(fail(format!(
                                        "choice {} effect item count must be 1..=999",
                                        choice.id
                                    )));
                                }
                            }
                            DialogueEffect::StartQuest { quest }
                            | DialogueEffect::CompleteQuest { quest } => {
                                if !quest_ids.contains(quest) {
                                    return Err(fail(format!(
                                        "choice {} effect quest {quest} does not exist",
                                        choice.id
                                    )));
                                }
                            }
                        }
                    }
                }
            }
        }

        if self.ui_screens.len() > 32 {
            return Err(ValidationError::InvalidUiScreen {
                screen: Id(0),
                reason: "at most 32 UI screens are allowed".to_string(),
            });
        }
        let mut ui_screen_names = BTreeSet::new();
        for screen in &self.ui_screens {
            if screen.name.trim().is_empty() {
                return Err(ValidationError::InvalidUiScreen {
                    screen: screen.id,
                    reason: "screen name must not be empty".to_string(),
                });
            }
            if !ui_screen_names.insert(screen.name.clone()) {
                return Err(ValidationError::InvalidUiScreen {
                    screen: screen.id,
                    reason: format!("duplicate UI screen name '{}'", screen.name),
                });
            }
            if screen.widgets.len() > 128 {
                return Err(ValidationError::InvalidUiScreen {
                    screen: screen.id,
                    reason: "at most 128 widgets per screen are allowed".to_string(),
                });
            }
            for widget in &screen.widgets {
                let fail = |reason: String| ValidationError::InvalidUiScreen {
                    screen: screen.id,
                    reason,
                };
                if widget.name.trim().is_empty() {
                    return Err(fail("widget name must not be empty".to_string()));
                }
                if widget.name.len() > 64 {
                    return Err(fail("widget name is too long".to_string()));
                }
                if widget.text.chars().count() > 200
                    || widget
                        .text_en
                        .as_deref()
                        .is_some_and(|text| text.chars().count() > 200)
                {
                    return Err(fail("widget text is too long".to_string()));
                }
                for (label, value) in [
                    ("x", widget.x),
                    ("y", widget.y),
                    ("width", widget.width),
                    ("height", widget.height),
                ] {
                    if !value.is_finite() || value.abs() > 4096.0 {
                        return Err(fail(format!("widget {label} must be finite and in range")));
                    }
                }
                if widget.width <= 0.0 || widget.height <= 0.0 {
                    return Err(fail("widget width/height must be positive".to_string()));
                }
                if !widget.font_size.is_finite() || !(8.0..=96.0).contains(&widget.font_size) {
                    return Err(fail("widget fontSize must be 8..=96".to_string()));
                }
                if let Some(binding) = &widget.binding {
                    match binding {
                        UiBinding::Variable { variable } => {
                            if !variable_ids.contains(variable) {
                                return Err(fail(format!(
                                    "widget '{}' binds missing variable {variable}",
                                    widget.name
                                )));
                            }
                            if matches!(widget.kind, UiWidgetKind::Bar)
                                && !numeric_variables.contains(variable)
                            {
                                return Err(fail(format!(
                                    "bar widget '{}' needs a numeric variable",
                                    widget.name
                                )));
                            }
                        }
                        UiBinding::Hearts | UiBinding::Timer => {}
                    }
                }
                if let Some(image) = widget.image {
                    if !sprite_ids.contains(&image) {
                        return Err(fail(format!(
                            "widget '{}' references missing sprite asset {image}",
                            widget.name
                        )));
                    }
                }
                if let Some(max_value) = widget.max_value {
                    if !max_value.is_finite() || max_value <= 0.0 {
                        return Err(fail("widget maxValue must be positive".to_string()));
                    }
                }
                match &widget.action {
                    UiAction::ChangeScene { scene } if !scene_ids.contains(scene) => {
                        return Err(fail(format!(
                            "widget '{}' action references missing scene {scene}",
                            widget.name
                        )));
                    }
                    UiAction::OpenScreen { screen: target } if !ui_screen_ids.contains(target) => {
                        return Err(fail(format!(
                            "widget '{}' action references missing screen {target}",
                            widget.name
                        )));
                    }
                    _ => {}
                }
            }
        }

        for behaviour in &self.behaviours {
            if behaviour.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "behaviour",
                    id: behaviour.id,
                });
            }
            if let Some(script) = &behaviour.script {
                if script.source.trim().is_empty() {
                    return Err(ValidationError::InvalidScript {
                        behaviour: behaviour.id,
                        reason: "source must not be empty".to_string(),
                    });
                }
                if script.source.len() > MAX_SCRIPT_BYTES {
                    return Err(ValidationError::InvalidScript {
                        behaviour: behaviour.id,
                        reason: format!(
                            "source is {} bytes (limit {MAX_SCRIPT_BYTES})",
                            script.source.len()
                        ),
                    });
                }
                if script.source.contains('\0') {
                    return Err(ValidationError::InvalidScript {
                        behaviour: behaviour.id,
                        reason: "source must not contain NUL bytes".to_string(),
                    });
                }
            }
            if let Some(owner) = behaviour.owner {
                if !entity_ids.contains(&owner) {
                    return Err(ValidationError::InvalidBehaviour {
                        behaviour: behaviour.id,
                        card: 0,
                        reason: format!("owner entity {owner} does not exist"),
                    });
                }
            }
            for (index, card) in behaviour.cards.iter().enumerate() {
                validate_behaviour_card(
                    behaviour.id,
                    index,
                    card,
                    &scene_ids,
                    &variable_ids,
                    &numeric_variables,
                    &entity_ids,
                )?;
            }
        }

        let mut animation_ids = BTreeSet::new();
        let mut animation_names = BTreeSet::new();
        for animation in &self.animations {
            animation_ids.insert(animation.id);
            if animation.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "animation",
                    id: animation.id,
                });
            }
            if !animation_names.insert(animation.name.clone()) {
                return Err(ValidationError::InvalidAnimation {
                    animation: animation.id,
                    reason: format!("duplicate animation name '{}'", animation.name),
                });
            }
            let Some(asset) = self.assets.iter().find(|a| a.id == animation.asset) else {
                return Err(ValidationError::InvalidAnimation {
                    animation: animation.id,
                    reason: format!("asset {} does not exist", animation.asset),
                });
            };
            if !matches!(asset.kind, AssetKind::Sprite | AssetKind::Tileset) {
                return Err(ValidationError::InvalidAnimation {
                    animation: animation.id,
                    reason: "animation asset must be a sprite or tileset".to_string(),
                });
            }
            if animation.frames.is_empty() {
                return Err(ValidationError::InvalidAnimation {
                    animation: animation.id,
                    reason: "frame list must not be empty".to_string(),
                });
            }
            for frame in &animation.frames {
                if *frame >= asset.frames.max(1) {
                    return Err(ValidationError::InvalidAnimation {
                        animation: animation.id,
                        reason: format!(
                            "frame {frame} is outside asset '{}' ({} frames)",
                            asset.name, asset.frames
                        ),
                    });
                }
            }
            if !animation.fps.is_finite() || animation.fps <= 0.0 || animation.fps > 120.0 {
                return Err(ValidationError::InvalidAnimation {
                    animation: animation.id,
                    reason: "fps must be between 0 and 120".to_string(),
                });
            }
            for event in &animation.events {
                if (event.frame as usize) >= animation.frames.len() {
                    return Err(ValidationError::InvalidAnimation {
                        animation: animation.id,
                        reason: format!("frame event at {} is outside the frame list", event.frame),
                    });
                }
                if event.kind.trim().is_empty() {
                    return Err(ValidationError::InvalidAnimation {
                        animation: animation.id,
                        reason: "frame event kind must not be empty".to_string(),
                    });
                }
            }
        }
        let mut machine_names = BTreeSet::new();
        for machine in &self.state_machines {
            if machine.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "state machine",
                    id: machine.id,
                });
            }
            if !machine_names.insert(machine.name.clone()) {
                return Err(ValidationError::InvalidStateMachine {
                    machine: machine.id,
                    reason: format!("duplicate state machine name '{}'", machine.name),
                });
            }
            if let Some(owner) = machine.owner {
                if !entity_ids.contains(&owner) {
                    return Err(ValidationError::InvalidStateMachine {
                        machine: machine.id,
                        reason: format!("owner entity {owner} does not exist"),
                    });
                }
            }
            if machine.states.is_empty() {
                return Err(ValidationError::InvalidStateMachine {
                    machine: machine.id,
                    reason: "state machine needs at least one state".to_string(),
                });
            }
            let mut state_names = BTreeSet::new();
            for state in &machine.states {
                if state.name.trim().is_empty() {
                    return Err(ValidationError::InvalidStateMachine {
                        machine: machine.id,
                        reason: "state name must not be empty".to_string(),
                    });
                }
                if !state_names.insert(state.name.clone()) {
                    return Err(ValidationError::InvalidStateMachine {
                        machine: machine.id,
                        reason: format!("duplicate state '{}'", state.name),
                    });
                }
                if !animation_ids.contains(&state.animation) {
                    return Err(ValidationError::InvalidStateMachine {
                        machine: machine.id,
                        reason: format!(
                            "state '{}' references missing animation {}",
                            state.name, state.animation
                        ),
                    });
                }
            }
            if !state_names.contains(&machine.initial) {
                return Err(ValidationError::InvalidStateMachine {
                    machine: machine.id,
                    reason: format!("initial state '{}' does not exist", machine.initial),
                });
            }
            for state in &machine.states {
                for transition in &state.transitions {
                    if !state_names.contains(&transition.to) {
                        return Err(ValidationError::InvalidStateMachine {
                            machine: machine.id,
                            reason: format!(
                                "state '{}' transitions to unknown state '{}'",
                                state.name, transition.to
                            ),
                        });
                    }
                    if let AnimationCondition::KeyDown { action } = &transition.condition {
                        if action.trim().is_empty() {
                            return Err(ValidationError::InvalidStateMachine {
                                machine: machine.id,
                                reason: "key condition needs an action".to_string(),
                            });
                        }
                    }
                    if let AnimationCondition::OnEvent { tag } = &transition.condition {
                        if tag.trim().is_empty() {
                            return Err(ValidationError::InvalidStateMachine {
                                machine: machine.id,
                                reason: "event condition needs a tag".to_string(),
                            });
                        }
                    }
                }
            }
        }

        let mut tile_property_tiles = BTreeSet::new();
        for entry in &self.tile_properties {
            if entry.tile == 0 {
                return Err(ValidationError::InvalidTilemap {
                    scene: Id(0),
                    layer: Id(0),
                    reason: "tile property override cannot target empty tile 0".to_string(),
                });
            }
            if !tile_property_tiles.insert(entry.tile) {
                return Err(ValidationError::InvalidTilemap {
                    scene: Id(0),
                    layer: Id(0),
                    reason: format!("duplicate properties for tile {}", entry.tile),
                });
            }
            if !entry.properties.conveyor.is_finite()
                || !(-500.0..=500.0).contains(&entry.properties.conveyor)
            {
                return Err(ValidationError::InvalidTilemap {
                    scene: Id(0),
                    layer: Id(0),
                    reason: format!("tile {} conveyor must be between -500 and 500", entry.tile),
                });
            }
            if !entry.properties.spring_power.is_finite()
                || !(50.0..=2000.0).contains(&entry.properties.spring_power)
            {
                return Err(ValidationError::InvalidTilemap {
                    scene: Id(0),
                    layer: Id(0),
                    reason: format!(
                        "tile {} springPower must be between 50 and 2000",
                        entry.tile
                    ),
                });
            }
        }

        for scene in &self.scenes {
            if scene.name.trim().is_empty() {
                return Err(ValidationError::EmptyName {
                    kind: "scene",
                    id: scene.id,
                });
            }
            if scene.size.width == 0 || scene.size.height == 0 {
                return Err(ValidationError::InvalidComponent {
                    entity: scene.id,
                    path: format!("scene.{}.size", scene.name),
                    reason: "width and height must be positive".to_string(),
                });
            }
            if let Some(background) = &scene.background {
                if !valid_color(background) {
                    return Err(ValidationError::InvalidComponent {
                        entity: scene.id,
                        path: format!("scene.{}.background", scene.name),
                        reason: "must be a #rrggbb colour".to_string(),
                    });
                }
            }
            for layer in &scene.layers {
                if layer.name.trim().is_empty() {
                    return Err(ValidationError::EmptyName {
                        kind: "tile layer",
                        id: layer.id,
                    });
                }
                if layer.tile_size == 0 {
                    return Err(ValidationError::InvalidTilemap {
                        scene: scene.id,
                        layer: layer.id,
                        reason: "tile size must be positive".to_string(),
                    });
                }
                if !layer.opacity.is_finite() || !(0.0..=1.0).contains(&layer.opacity) {
                    return Err(ValidationError::InvalidTilemap {
                        scene: scene.id,
                        layer: layer.id,
                        reason: "layer opacity must be between 0 and 1".to_string(),
                    });
                }
                if !layer.parallax_x.is_finite()
                    || !layer.parallax_y.is_finite()
                    || !(-8.0..=8.0).contains(&layer.parallax_x)
                    || !(-8.0..=8.0).contains(&layer.parallax_y)
                {
                    return Err(ValidationError::InvalidTilemap {
                        scene: scene.id,
                        layer: layer.id,
                        reason: "parallax factors must be finite numbers between -8 and 8"
                            .to_string(),
                    });
                }
                let cols = scene.size.width.div_ceil(layer.tile_size);
                let rows = scene.size.height.div_ceil(layer.tile_size);
                let mut last_chunk: Option<(u32, u32)> = None;
                for chunk in &layer.chunks {
                    let current = (chunk.y, chunk.x);
                    if let Some(previous) = last_chunk {
                        if current <= previous {
                            return Err(ValidationError::InvalidTilemap {
                                scene: scene.id,
                                layer: layer.id,
                                reason: "chunks are not in canonical order".to_string(),
                            });
                        }
                    }
                    last_chunk = Some(current);
                    if chunk.cells.is_empty() {
                        return Err(ValidationError::InvalidTilemap {
                            scene: scene.id,
                            layer: layer.id,
                            reason: "empty chunks are not stored".to_string(),
                        });
                    }
                    let mut last_cell: Option<(u32, u32)> = None;
                    for cell in &chunk.cells {
                        if cell.x >= TILE_CHUNK_SIZE || cell.y >= TILE_CHUNK_SIZE {
                            return Err(ValidationError::InvalidTilemap {
                                scene: scene.id,
                                layer: layer.id,
                                reason: "cell coordinates must be within a 32x32 chunk".to_string(),
                            });
                        }
                        if cell.tile == 0 {
                            return Err(ValidationError::InvalidTilemap {
                                scene: scene.id,
                                layer: layer.id,
                                reason: "empty cells are not stored".to_string(),
                            });
                        }
                        let current_cell = (cell.y, cell.x);
                        if let Some(previous) = last_cell {
                            if current_cell <= previous {
                                return Err(ValidationError::InvalidTilemap {
                                    scene: scene.id,
                                    layer: layer.id,
                                    reason: "cells are not in canonical order".to_string(),
                                });
                            }
                        }
                        last_cell = Some(current_cell);
                        let world_x = chunk.x * TILE_CHUNK_SIZE + cell.x;
                        let world_y = chunk.y * TILE_CHUNK_SIZE + cell.y;
                        if world_x >= cols || world_y >= rows {
                            return Err(ValidationError::InvalidTilemap {
                                scene: scene.id,
                                layer: layer.id,
                                reason: "tile is outside the scene bounds".to_string(),
                            });
                        }
                    }
                }
            }
            for entity in &scene.entities {
                if entity.name.trim().is_empty() {
                    return Err(ValidationError::EmptyName {
                        kind: "entity",
                        id: entity.id,
                    });
                }
                let mut kinds = BTreeSet::new();
                let mut last_kind: Option<ComponentKind> = None;
                for component in &entity.components {
                    let kind = component.kind();
                    if !kinds.insert(kind) {
                        return Err(ValidationError::DuplicateComponent {
                            entity: entity.id,
                            kind,
                        });
                    }
                    if let Some(last) = last_kind {
                        if kind < last {
                            return Err(ValidationError::NonCanonicalComponentOrder(entity.id));
                        }
                    }
                    last_kind = Some(kind);
                    validate_component(
                        entity.id,
                        component,
                        &asset_ids,
                        &variable_ids,
                        &scene_ids,
                        &numeric_variables,
                        &entity_ids,
                        &dialogue_ids,
                    )?;
                }
                if !kinds.contains(&ComponentKind::Transform) {
                    return Err(ValidationError::MissingTransform(entity.id));
                }
                if kinds.contains(&ComponentKind::TopDownMotor)
                    && kinds.contains(&ComponentKind::PlatformerMotor)
                {
                    return Err(ValidationError::InvalidComponent {
                        entity: entity.id,
                        path: "topDownMotor".to_string(),
                        reason: "an entity cannot have both a platformer and a top-down motor"
                            .to_string(),
                    });
                }
                let motor_count = [
                    ComponentKind::PlatformerMotor,
                    ComponentKind::TopDownMotor,
                    ComponentKind::RunnerMotor,
                ]
                .iter()
                .filter(|kind| kinds.contains(kind))
                .count();
                if motor_count > 1 {
                    return Err(ValidationError::InvalidComponent {
                        entity: entity.id,
                        path: "runnerMotor".to_string(),
                        reason: "an entity can only have one movement motor".to_string(),
                    });
                }
            }
        }
        Ok(())
    }
}

fn finite(owner: Id, path: &str, value: f32) -> Result<(), ValidationError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ValidationError::InvalidComponent {
            entity: owner,
            path: path.to_string(),
            reason: "must be finite".to_string(),
        })
    }
}

fn non_negative(owner: Id, path: &str, value: f32) -> Result<(), ValidationError> {
    finite(owner, path, value)?;
    if value < 0.0 {
        return Err(ValidationError::InvalidComponent {
            entity: owner,
            path: path.to_string(),
            reason: "must not be negative".to_string(),
        });
    }
    Ok(())
}

fn positive(owner: Id, path: &str, value: f32) -> Result<(), ValidationError> {
    finite(owner, path, value)?;
    if value <= 0.0 {
        return Err(ValidationError::InvalidComponent {
            entity: owner,
            path: path.to_string(),
            reason: "must be positive".to_string(),
        });
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_behaviour_card(
    behaviour: Id,
    card: usize,
    entry: &BehaviourCard,
    scene_ids: &BTreeSet<Id>,
    variable_ids: &BTreeSet<Id>,
    numeric_variables: &BTreeSet<Id>,
    entity_ids: &BTreeSet<Id>,
) -> Result<(), ValidationError> {
    let fail = |reason: String| ValidationError::InvalidBehaviour {
        behaviour,
        card,
        reason,
    };
    match &entry.trigger {
        BehaviourTrigger::OnKeyPressed { action } => {
            const ACTIONS: [&str; 6] = ["left", "right", "up", "down", "jump", "run"];
            if !ACTIONS.contains(&action.as_str()) {
                return Err(fail(format!("unknown key action '{action}'")));
            }
        }
        BehaviourTrigger::OnCollide { tag }
        | BehaviourTrigger::OnTriggerEnter { tag }
        | BehaviourTrigger::OnTriggerExit { tag } => {
            if tag.trim().is_empty() {
                return Err(fail("trigger tag must not be empty".to_string()));
            }
        }
        BehaviourTrigger::OnStart
        | BehaviourTrigger::OnUpdate
        | BehaviourTrigger::OnCollect
        | BehaviourTrigger::OnBlockOnTarget
        | BehaviourTrigger::OnHealthZero => {}
        BehaviourTrigger::OnVariableChanged { variable } => {
            if !numeric_variables.contains(variable) {
                return Err(fail(format!(
                    "trigger variable {variable} does not exist or is not numeric"
                )));
            }
        }
        BehaviourTrigger::OnTimer { seconds } => {
            if !seconds.is_finite() || *seconds <= 0.0 || *seconds > 3600.0 {
                return Err(fail("timer seconds must be between 0 and 3600".to_string()));
            }
        }
        BehaviourTrigger::OnEvent { name } => {
            if name.trim().is_empty() || name.len() > 60 {
                return Err(fail("event name must not be empty".to_string()));
            }
        }
    }
    match &entry.action {
        BehaviourAction::MoveWithKeys { speed } => {
            if !speed.is_finite() || *speed < 0.0 {
                return Err(fail(
                    "move speed must be finite and non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::Jump { power } => {
            if !power.is_finite() || *power < 0.0 {
                return Err(fail(
                    "jump power must be finite and non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::AddToVariable { variable, amount } => {
            if !variable_ids.contains(variable) {
                return Err(fail(format!("variable {variable} does not exist")));
            }
            if !amount.is_finite() {
                return Err(fail("variable amount must be finite".to_string()));
            }
        }
        BehaviourAction::TakeDamage { amount } => {
            if !amount.is_finite() || *amount <= 0.0 {
                return Err(fail(
                    "damage amount must be positive and finite".to_string(),
                ));
            }
        }
        BehaviourAction::ChangeScene { scene } => {
            if !scene_ids.contains(scene) {
                return Err(fail(format!("scene {scene} does not exist")));
            }
        }
        BehaviourAction::ReachGoal | BehaviourAction::DestroySelf => {}
        BehaviourAction::Patrol { speed } => {
            if !speed.is_finite() || *speed < 0.0 {
                return Err(fail(
                    "patrol speed must be finite and non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::PlaySound { clip, volume } => {
            if clip.trim().is_empty() {
                return Err(fail("sound clip must not be empty".to_string()));
            }
            if clip.len() > 80 {
                return Err(fail("sound clip name is too long".to_string()));
            }
            if !volume.is_finite() || !(0.0..=1.0).contains(volume) {
                return Err(fail("sound volume must be between 0 and 1".to_string()));
            }
        }
        BehaviourAction::StopSound { clip } => {
            if clip.len() > 80 {
                return Err(fail("sound clip name is too long".to_string()));
            }
        }
        BehaviourAction::PlayMusic { clip, crossfade } => {
            if clip.trim().is_empty() {
                return Err(fail("music clip must not be empty".to_string()));
            }
            if !crossfade.is_finite() || !(0.0..=5.0).contains(crossfade) {
                return Err(fail("music crossfade must be between 0 and 5".to_string()));
            }
        }
        BehaviourAction::CameraShake { strength, duration } => {
            if !strength.is_finite() || !(0.0..=1.0).contains(strength) {
                return Err(fail(
                    "camera shake strength must be between 0 and 1".to_string(),
                ));
            }
            if !duration.is_finite() || *duration < 0.0 {
                return Err(fail(
                    "camera shake duration must be non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::CameraPan { x, y, duration } => {
            if !x.is_finite() || !y.is_finite() {
                return Err(fail("camera pan target must be finite".to_string()));
            }
            if !duration.is_finite() || *duration < 0.0 {
                return Err(fail("camera pan duration must be non-negative".to_string()));
            }
        }
        BehaviourAction::CameraZoom { zoom, duration } => {
            if !zoom.is_finite() || !(0.25..=4.0).contains(zoom) {
                return Err(fail("camera zoom must be between 0.25 and 4".to_string()));
            }
            if !duration.is_finite() || *duration < 0.0 {
                return Err(fail(
                    "camera zoom duration must be non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::CameraFollow { target } => {
            if target.trim().is_empty() {
                return Err(fail("camera follow target must not be empty".to_string()));
            }
        }
        BehaviourAction::ChangeVariable {
            variable,
            op,
            value,
            value_max,
        } => {
            if !variable_ids.contains(variable) {
                return Err(fail(format!("variable {variable} does not exist")));
            }
            if !numeric_variables.contains(variable) {
                return Err(fail(format!("variable {variable} is not numeric")));
            }
            if !value.is_finite() {
                return Err(fail("variable value must be finite".to_string()));
            }
            if matches!(op, VariableOp::Random) {
                let Some(max) = value_max else {
                    return Err(fail("random range needs a maximum value".to_string()));
                };
                if !max.is_finite() || max < value {
                    return Err(fail("random range maximum must be >= minimum".to_string()));
                }
            }
            if matches!(op, VariableOp::Div) && value.abs() < 1e-9 {
                return Err(fail("division by zero is not allowed".to_string()));
            }
        }
        BehaviourAction::Wait { seconds } => {
            if !seconds.is_finite() || *seconds < 0.0 || *seconds > 3600.0 {
                return Err(fail("wait seconds must be between 0 and 3600".to_string()));
            }
        }
        BehaviourAction::TweenTo { x, y, duration } => {
            if !x.is_finite() || !y.is_finite() {
                return Err(fail("tween target must be finite".to_string()));
            }
            if !duration.is_finite() || *duration < 0.0 || *duration > 3600.0 {
                return Err(fail(
                    "tween duration must be between 0 and 3600".to_string(),
                ));
            }
        }
        BehaviourAction::Spawn {
            entity,
            x,
            y,
            spread,
        } => {
            if !entity_ids.contains(entity) {
                return Err(fail(format!("spawn entity {entity} does not exist")));
            }
            if !x.is_finite() || !y.is_finite() || !spread.is_finite() || *spread < 0.0 {
                return Err(fail(
                    "spawn target/spread must be finite and non-negative".to_string(),
                ));
            }
        }
        BehaviourAction::BroadcastEvent { name } => {
            if name.trim().is_empty() || name.len() > 60 {
                return Err(fail("event name must not be empty".to_string()));
            }
        }
        BehaviourAction::ChasePlayer { speed } | BehaviourAction::Wander { speed } => {
            if !speed.is_finite() || *speed < 0.0 || *speed > 4000.0 {
                return Err(fail(
                    "top-down move speed must be finite and between 0 and 4000".to_string(),
                ));
            }
        }
        BehaviourAction::ShootAtPlayer { entity, speed } => {
            if !entity_ids.contains(entity) {
                return Err(fail(format!("projectile entity {entity} does not exist")));
            }
            if !speed.is_finite() || *speed <= 0.0 || *speed > 4000.0 {
                return Err(fail(
                    "projectile speed must be finite and between 0 and 4000".to_string(),
                ));
            }
        }
        BehaviourAction::ChangeSceneIf {
            scene,
            variable,
            at_least,
            ..
        } => {
            if !scene_ids.contains(scene) {
                return Err(fail(format!("scene {scene} does not exist")));
            }
            if !variable_ids.contains(variable) {
                return Err(fail(format!("variable {variable} does not exist")));
            }
            if !numeric_variables.contains(variable) {
                return Err(fail(format!("variable {variable} is not numeric")));
            }
            if !at_least.is_finite() {
                return Err(fail("door threshold must be finite".to_string()));
            }
        }
        BehaviourAction::Burst {
            count,
            speed,
            lifetime,
            ..
        } => {
            if !(1..=512).contains(count) {
                return Err(fail(
                    "particle burst count must be between 1 and 512".to_string(),
                ));
            }
            if !speed.is_finite() || *speed < 0.0 || *speed > 2000.0 {
                return Err(fail(
                    "particle burst speed must be between 0 and 2000".to_string(),
                ));
            }
            if !lifetime.is_finite() || !(0.05..=10.0).contains(lifetime) {
                return Err(fail(
                    "particle burst lifetime must be between 0.05 and 10".to_string(),
                ));
            }
        }
        BehaviourAction::HitStop { ticks } => {
            if !(1..=60).contains(ticks) {
                return Err(fail("hit-stop ticks must be between 1 and 60".to_string()));
            }
        }
        BehaviourAction::Flash {
            color,
            duration_ticks,
        } => {
            if !valid_color(color) {
                return Err(fail("flash colour must be #rrggbb".to_string()));
            }
            if !(1..=120).contains(duration_ticks) {
                return Err(fail(
                    "flash duration must be between 1 and 120 ticks".to_string(),
                ));
            }
        }
        BehaviourAction::Squash {
            amount,
            duration_ticks,
        } => {
            if !amount.is_finite() || !(0.05..=0.8).contains(amount) {
                return Err(fail(
                    "squash amount must be between 0.05 and 0.8".to_string(),
                ));
            }
            if !(2..=120).contains(duration_ticks) {
                return Err(fail(
                    "squash duration must be between 2 and 120 ticks".to_string(),
                ));
            }
        }
        BehaviourAction::TweenScale {
            scale_x,
            scale_y,
            duration,
        } => {
            if !scale_x.is_finite()
                || !scale_y.is_finite()
                || !(0.05..=10.0).contains(scale_x)
                || !(0.05..=10.0).contains(scale_y)
            {
                return Err(fail(
                    "tween scale must be finite and between 0.05 and 10".to_string(),
                ));
            }
            if !duration.is_finite() || *duration < 0.0 || *duration > 3600.0 {
                return Err(fail(
                    "tween scale duration must be between 0 and 3600".to_string(),
                ));
            }
        }
        BehaviourAction::TweenOpacity { opacity, duration } => {
            if !opacity.is_finite() || !(0.0..=1.0).contains(opacity) {
                return Err(fail("tween opacity must be between 0 and 1".to_string()));
            }
            if !duration.is_finite() || *duration < 0.0 || *duration > 3600.0 {
                return Err(fail(
                    "tween opacity duration must be between 0 and 3600".to_string(),
                ));
            }
        }
    }
    Ok(())
}

fn valid_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[allow(clippy::too_many_arguments)]
fn validate_component(
    entity: Id,
    component: &Component,
    asset_ids: &BTreeSet<Id>,
    variable_ids: &BTreeSet<Id>,
    scene_ids: &BTreeSet<Id>,
    numeric_variables: &BTreeSet<Id>,
    entity_ids: &BTreeSet<Id>,
    dialogue_ids: &BTreeSet<Id>,
) -> Result<(), ValidationError> {
    match component {
        Component::Transform(c) => {
            finite(entity, "transform.x", c.x)?;
            finite(entity, "transform.y", c.y)?;
            finite(entity, "transform.rotation", c.rotation)?;
            finite(entity, "transform.scaleX", c.scale_x)?;
            finite(entity, "transform.scaleY", c.scale_y)?;
        }
        Component::Sprite(c) => {
            if let Some(asset) = c.asset {
                if !asset_ids.contains(&asset) {
                    return Err(ValidationError::DanglingAssetRef { entity, asset });
                }
            }
            finite(entity, "sprite.opacity", c.opacity)?;
            if !(0.0..=1.0).contains(&c.opacity) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "sprite.opacity".to_string(),
                    reason: "must be between 0 and 1".to_string(),
                });
            }
            if !valid_color(&c.tint) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "sprite.tint".to_string(),
                    reason: "must be #rrggbb".to_string(),
                });
            }
        }
        Component::Body(c) => {
            positive(entity, "body.width", c.width)?;
            positive(entity, "body.height", c.height)?;
            finite(entity, "body.offsetX", c.offset_x)?;
            finite(entity, "body.offsetY", c.offset_y)?;
        }
        Component::PlatformerMotor(c) => {
            non_negative(entity, "platformerMotor.moveSpeed", c.move_speed)?;
            non_negative(entity, "platformerMotor.jumpPower", c.jump_power)?;
            non_negative(entity, "platformerMotor.coyoteTime", c.coyote_time)?;
            non_negative(entity, "platformerMotor.jumpBuffer", c.jump_buffer)?;
            non_negative(entity, "platformerMotor.maxFall", c.max_fall)?;
            non_negative(entity, "platformerMotor.gravity", c.gravity)?;
            positive(entity, "platformerMotor.fallMultiplier", c.fall_multiplier)?;
            positive(entity, "platformerMotor.apexHang", c.apex_hang)?;
            non_negative(entity, "platformerMotor.apexThreshold", c.apex_threshold)?;
            non_negative(entity, "platformerMotor.groundAccel", c.ground_accel)?;
            non_negative(entity, "platformerMotor.airAccel", c.air_accel)?;
            non_negative(entity, "platformerMotor.friction", c.friction)?;
            non_negative(entity, "platformerMotor.wallJumpPower", c.wall_jump_power)?;
            non_negative(entity, "platformerMotor.wallSlideSpeed", c.wall_slide_speed)?;
            non_negative(entity, "platformerMotor.dashSpeed", c.dash_speed)?;
            if !(1..=60).contains(&c.dash_ticks) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "platformerMotor.dashTicks".to_string(),
                    reason: "must be between 1 and 60".to_string(),
                });
            }
            if c.dash_cooldown > 600 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "platformerMotor.dashCooldown".to_string(),
                    reason: "must be at most 600".to_string(),
                });
            }
        }
        Component::TopDownMotor(c) => {
            non_negative(entity, "topDownMotor.moveSpeed", c.move_speed)?;
            non_negative(entity, "topDownMotor.acceleration", c.acceleration)?;
            non_negative(entity, "topDownMotor.friction", c.friction)?;
            non_negative(entity, "topDownMotor.pushStrength", c.push_strength)?;
        }
        Component::RunnerMotor(c) => {
            positive(entity, "runnerMotor.baseSpeed", c.base_speed)?;
            positive(entity, "runnerMotor.maxSpeed", c.max_speed)?;
            if c.max_speed < c.base_speed {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "runnerMotor.maxSpeed".to_string(),
                    reason: "must be at least baseSpeed".to_string(),
                });
            }
            non_negative(entity, "runnerMotor.speedRamp", c.speed_ramp)?;
            positive(entity, "runnerMotor.jumpPower", c.jump_power)?;
            positive(entity, "runnerMotor.gravity", c.gravity)?;
            positive(entity, "runnerMotor.slideSeconds", c.slide_seconds)?;
        }
        Component::GridMotor(c) => {
            if c.par_moves > 1000 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "gridMotor.parMoves".to_string(),
                    reason: "must be at most 1000".to_string(),
                });
            }
        }
        Component::MovingPlatform(c) => {
            finite(entity, "movingPlatform.amplitudeX", c.amplitude_x)?;
            finite(entity, "movingPlatform.amplitudeY", c.amplitude_y)?;
            if c.amplitude_x.abs() > 2000.0 || c.amplitude_y.abs() > 2000.0 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "movingPlatform.amplitudeX".to_string(),
                    reason: "amplitudes must be at most 2000 px".to_string(),
                });
            }
            if !(2..=1200).contains(&c.period_ticks) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "movingPlatform.periodTicks".to_string(),
                    reason: "must be between 2 and 1200".to_string(),
                });
            }
            if c.phase_ticks > 1200 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "movingPlatform.phaseTicks".to_string(),
                    reason: "must be at most 1200".to_string(),
                });
            }
        }
        Component::Crumble(c) => {
            if !(1..=600).contains(&c.delay_ticks) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "crumble.delayTicks".to_string(),
                    reason: "must be between 1 and 600".to_string(),
                });
            }
            if !(1..=1800).contains(&c.respawn_ticks) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "crumble.respawnTicks".to_string(),
                    reason: "must be between 1 and 1800".to_string(),
                });
            }
        }
        Component::Health(c) => {
            positive(entity, "health.max", c.max)?;
            finite(entity, "health.current", c.current)?;
            if c.current < 0.0 || c.current > c.max {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "health.current".to_string(),
                    reason: "must be between 0 and max".to_string(),
                });
            }
            non_negative(entity, "health.invincibleTime", c.invincible_time)?;
        }
        Component::Damage(c) => {
            non_negative(entity, "damage.amount", c.amount)?;
            non_negative(entity, "damage.knockback", c.knockback)?;
            if c.team.trim().is_empty() {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "damage.team".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
        }
        Component::Collectible(c) => {
            if let Some(variable) = c.variable {
                if !variable_ids.contains(&variable) {
                    return Err(ValidationError::DanglingVariableRef { entity, variable });
                }
            }
            finite(entity, "collectible.amount", c.amount)?;
        }
        Component::CameraTarget(c) => {
            finite(entity, "cameraTarget.weight", c.weight)?;
            if !(0.0..=10.0).contains(&c.weight) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "cameraTarget.weight".to_string(),
                    reason: "must be between 0 and 10".to_string(),
                });
            }
            finite(entity, "cameraTarget.lookahead", c.lookahead)?;
            if !(0.0..=500.0).contains(&c.lookahead) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "cameraTarget.lookahead".to_string(),
                    reason: "must be between 0 and 500".to_string(),
                });
            }
        }
        Component::SoundEmitter(c) => {
            if c.clip.trim().is_empty() {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "soundEmitter.clip".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            finite(entity, "soundEmitter.volume", c.volume)?;
            if !(0.0..=1.0).contains(&c.volume) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "soundEmitter.volume".to_string(),
                    reason: "must be between 0 and 1".to_string(),
                });
            }
        }
        Component::EnemyAi(c) => {
            finite(entity, "enemyAi.perceptionRadius", c.perception_radius)?;
            if !(0.0..=1600.0).contains(&c.perception_radius) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.perceptionRadius".to_string(),
                    reason: "must be between 0 and 1600".to_string(),
                });
            }
            finite(entity, "enemyAi.speed", c.speed)?;
            if !(0.0..=2000.0).contains(&c.speed) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.speed".to_string(),
                    reason: "must be between 0 and 2000".to_string(),
                });
            }
            finite(entity, "enemyAi.difficulty", c.difficulty)?;
            if !(0.25..=3.0).contains(&c.difficulty) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.difficulty".to_string(),
                    reason: "must be between 0.25 and 3".to_string(),
                });
            }
            finite(entity, "enemyAi.attackRange", c.attack_range)?;
            if !(0.0..=800.0).contains(&c.attack_range) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.attackRange".to_string(),
                    reason: "must be between 0 and 800".to_string(),
                });
            }
            if !(1..=600).contains(&c.attack_cooldown_ticks) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.attackCooldownTicks".to_string(),
                    reason: "must be between 1 and 600".to_string(),
                });
            }
            finite(entity, "enemyAi.projectileSpeed", c.projectile_speed)?;
            if !(0.0..=4000.0).contains(&c.projectile_speed) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.projectileSpeed".to_string(),
                    reason: "must be between 0 and 4000".to_string(),
                });
            }
            if let Some(projectile) = c.projectile {
                if !entity_ids.contains(&projectile) {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: "enemyAi.projectile".to_string(),
                        reason: format!("projectile entity {projectile} does not exist"),
                    });
                }
            }
            if c.waypoints.len() > 16 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "enemyAi.waypoints".to_string(),
                    reason: "at most 16 waypoints are allowed".to_string(),
                });
            }
            for waypoint in &c.waypoints {
                finite(entity, "enemyAi.waypoints.x", waypoint.x)?;
                finite(entity, "enemyAi.waypoints.y", waypoint.y)?;
            }
        }
        Component::BossPattern(c) => {
            if c.phases.is_empty() || c.phases.len() > 6 {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "bossPattern.phases".to_string(),
                    reason: "boss needs between 1 and 6 phases".to_string(),
                });
            }
            let mut previous = 1.01_f32;
            for phase in &c.phases {
                if phase.name.trim().is_empty() || phase.name.len() > 60 {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: "bossPattern.phases.name".to_string(),
                        reason: "phase name must not be empty or too long".to_string(),
                    });
                }
                if !phase.hp_ratio.is_finite()
                    || phase.hp_ratio <= 0.0
                    || phase.hp_ratio > 1.0
                    || phase.hp_ratio >= previous
                {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: "bossPattern.phases.hpRatio".to_string(),
                        reason: "phase thresholds must be finite, descending and in (0, 1]"
                            .to_string(),
                    });
                }
                previous = phase.hp_ratio;
                if !(1..=600).contains(&phase.interval_ticks) {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: "bossPattern.phases.intervalTicks".to_string(),
                        reason: "phase interval must be between 1 and 600".to_string(),
                    });
                }
                for (index, card) in phase.cards.iter().enumerate() {
                    validate_behaviour_card(
                        entity,
                        index,
                        card,
                        scene_ids,
                        variable_ids,
                        numeric_variables,
                        entity_ids,
                    )?;
                }
            }
        }
        Component::ParticleEmitter(c) => {
            finite(entity, "particleEmitter.rate", c.rate)?;
            if !(0.0..=500.0).contains(&c.rate) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.rate".to_string(),
                    reason: "must be between 0 and 500 particles per second".to_string(),
                });
            }
            finite(entity, "particleEmitter.lifetime", c.lifetime)?;
            if !(0.05..=10.0).contains(&c.lifetime) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.lifetime".to_string(),
                    reason: "must be between 0.05 and 10 seconds".to_string(),
                });
            }
            finite(entity, "particleEmitter.speed", c.speed)?;
            if !(0.0..=2000.0).contains(&c.speed) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.speed".to_string(),
                    reason: "must be between 0 and 2000".to_string(),
                });
            }
            finite(entity, "particleEmitter.spread", c.spread)?;
            if !(0.0..=360.0).contains(&c.spread) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.spread".to_string(),
                    reason: "must be between 0 and 360 degrees".to_string(),
                });
            }
            finite(entity, "particleEmitter.size", c.size)?;
            if !(0.5..=64.0).contains(&c.size) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.size".to_string(),
                    reason: "must be between 0.5 and 64".to_string(),
                });
            }
            if !valid_color(&c.color) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "particleEmitter.color".to_string(),
                    reason: "must be #rrggbb".to_string(),
                });
            }
        }
        Component::Npc(c) => {
            if !dialogue_ids.contains(&c.dialogue) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "npc.dialogue".to_string(),
                    reason: "references a missing dialogue".to_string(),
                });
            }
            for (field, prompt) in [
                ("npc.promptFa", &c.prompt_fa),
                ("npc.promptEn", &c.prompt_en),
            ] {
                if prompt.trim().is_empty() || prompt.chars().count() > 60 {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: field.to_string(),
                        reason: "prompt must be non-empty and at most 60 chars".to_string(),
                    });
                }
            }
            finite(entity, "npc.range", c.range)?;
            if !(8.0..=512.0).contains(&c.range) {
                return Err(ValidationError::InvalidComponent {
                    entity,
                    path: "npc.range".to_string(),
                    reason: "range must be between 8 and 512".to_string(),
                });
            }
        }
        Component::Tag(c) => {
            for tag in &c.tags {
                if tag.trim().is_empty() {
                    return Err(ValidationError::InvalidComponent {
                        entity,
                        path: "tag.tags".to_string(),
                        reason: "tags must not be empty".to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectFileError {
    #[error("invalid project: {0}")]
    Validation(#[from] ValidationError),
    #[error("invalid project JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Serializes a project deterministically (canonical pretty JSON + trailing newline).
///
/// Requires: `project.validate()` is `Ok`.
/// Ensures: parsing the output yields an equal project, and serializing the
/// same project twice yields identical bytes.
pub fn serialize_project(project: &Project) -> Result<String, ProjectFileError> {
    project.validate()?;
    let mut out = serde_json::to_string_pretty(project)?;
    out.push('\n');
    Ok(out)
}

/// Non-blocking animation warnings (docs/13): states that cannot be reached
/// from the initial state are reported, never silently ignored.
pub fn animation_warnings(project: &Project) -> Vec<String> {
    let mut warnings = Vec::new();
    for machine in &project.state_machines {
        let mut reachable: BTreeSet<String> = BTreeSet::new();
        let mut queue: Vec<String> = vec![machine.initial.clone()];
        while let Some(name) = queue.pop() {
            if !reachable.insert(name.clone()) {
                continue;
            }
            if let Some(state) = machine.states.iter().find(|s| s.name == name) {
                for transition in &state.transitions {
                    if !reachable.contains(&transition.to) {
                        queue.push(transition.to.clone());
                    }
                }
            }
        }
        for state in &machine.states {
            if !reachable.contains(&state.name) {
                warnings.push(format!(
                    "state machine '{}': state '{}' is unreachable from '{}'",
                    machine.name, state.name, machine.initial
                ));
            }
        }
    }
    warnings
}

/// Non-blocking dialogue warnings (docs/13, stage 27): dead-end nodes and
/// nodes unreachable from the start are listed, never silently ignored.
pub fn dialogue_warnings(project: &Project) -> Vec<String> {
    let mut warnings = Vec::new();
    for dialogue in &project.dialogues {
        warnings.extend(dialogue.analyze().warnings);
    }
    warnings
}

/// Parses and validates a project file.
///
/// Ensures: returned project satisfies IR invariants.
pub fn deserialize_project(json: &str) -> Result<Project, ProjectFileError> {
    let project: Project = serde_json::from_str(json)?;
    project.validate()?;
    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> Project {
        let mut project = Project::new("Sample");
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
        let mut entity = Entity::new(entity_id, "Hero", Transform::default());
        entity.components.push(Component::Sprite(Sprite {
            asset: Some(asset_id),
            ..Sprite::default()
        }));
        entity.components.push(Component::Collectible(Collectible {
            variable: Some(var_id),
            ..Collectible::default()
        }));
        let mut scene = Scene::new(scene_id, "Level 1");
        scene.entities.push(entity);
        project.scenes.push(scene);
        project
    }

    #[test]
    fn default_project_is_valid_and_round_trips_deterministically() {
        let project = sample_project();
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
        project.scenes.push(Scene::new(id, "A"));
        project.scenes.push(Scene::new(id, "B"));
        project.next_id = 2;
        assert_eq!(project.validate(), Err(ValidationError::DuplicateId(id)));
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

    #[test]
    fn validation_rejects_dangling_asset_reference() {
        let mut project = sample_project();
        let entity = &mut project.scenes[0].entities[0];
        let Some(Component::Sprite(sprite)) = entity.component_mut(ComponentKind::Sprite) else {
            panic!("sprite missing from fixture");
        };
        sprite.asset = Some(Id(999));
        assert!(matches!(
            project.validate(),
            Err(ValidationError::DanglingAssetRef { asset: Id(999), .. })
        ));
    }

    #[test]
    fn validation_rejects_missing_transform() {
        let mut project = sample_project();
        project.scenes[0].entities[0].components.clear();
        assert!(matches!(
            project.validate(),
            Err(ValidationError::MissingTransform(_))
        ));
    }

    #[test]
    fn validation_rejects_duplicate_variable_names() {
        let mut project = sample_project();
        let id = project.allocate_id();
        project
            .variables
            .push(Variable::global(id, "coins", VariableValue::Number(1.0)));
        assert!(matches!(
            project.validate(),
            Err(ValidationError::DuplicateVariableName { .. })
        ));
    }

    #[test]
    fn validation_rejects_non_finite_numbers() {
        let mut project = sample_project();
        let Some(Component::Transform(transform)) =
            project.scenes[0].entities[0].component_mut(ComponentKind::Transform)
        else {
            panic!("transform missing from fixture");
        };
        transform.x = f32::NAN;
        assert!(matches!(
            project.validate(),
            Err(ValidationError::InvalidComponent { .. })
        ));
    }

    #[test]
    fn tile_layer_stores_sparse_chunks_canonically_and_clears() {
        let mut layer = TileLayer::new(Id(9), "زمین", TileLayerKind::Ground);
        layer.set_tile(0, 0, 1);
        layer.set_tile(33, 70, 2);
        layer.set_tile(33, 70, 3);
        assert_eq!(layer.get_tile(0, 0), 1);
        assert_eq!(layer.get_tile(33, 70), 3);
        assert_eq!(layer.get_tile(32, 32), 0);
        assert_eq!(layer.chunks.len(), 2);
        assert_eq!((layer.chunks[0].x, layer.chunks[0].y), (0, 0));
        assert_eq!((layer.chunks[1].x, layer.chunks[1].y), (1, 2));
        layer.set_tile(0, 0, 0);
        assert_eq!(layer.chunks.len(), 1);
        layer.set_tile(33, 70, 0);
        assert!(layer.chunks.is_empty());
    }

    #[test]
    fn validation_rejects_out_of_bounds_and_non_canonical_tiles() {
        let mut project = sample_project();
        let layer_id = project.allocate_id();
        let mut layer = TileLayer::new(layer_id, "Ground", TileLayerKind::Ground);
        layer.set_tile(0, 0, 1);
        // 960x540 / 32 = 30 x 17 tiles; x=30 is outside.
        layer.set_tile(30, 0, 1);
        project.scenes[0].layers.push(layer);
        assert!(matches!(
            project.validate(),
            Err(ValidationError::InvalidTilemap { layer, .. }) if layer == layer_id
        ));

        let mut project = sample_project();
        let layer_id = project.allocate_id();
        let mut layer = TileLayer::new(layer_id, "Ground", TileLayerKind::Ground);
        layer.chunks.push(TileChunk {
            x: 0,
            y: 0,
            cells: vec![
                TileCell {
                    x: 1,
                    y: 0,
                    tile: 1,
                },
                TileCell {
                    x: 0,
                    y: 0,
                    tile: 1,
                },
            ],
        });
        project.scenes[0].layers.push(layer);
        assert!(matches!(
            project.validate(),
            Err(ValidationError::InvalidTilemap { .. })
        ));
    }

    #[test]
    fn neighbour_mask_and_autotile_cover_all_256_masks() {
        let mut layer = TileLayer::new(Id(1), "Ground", TileLayerKind::Ground);
        for y in 0..3 {
            for x in 0..3 {
                layer.set_tile(x, y, 1);
            }
        }
        assert_eq!(neighbour_mask(&layer, 1, 1), 0xFF);
        assert_eq!(neighbour_mask(&layer, 0, 0), 4 | 8 | 16); // E, SE, S occupied
        let mut seen_full = std::collections::BTreeSet::new();
        let mut seen_blob = std::collections::BTreeSet::new();
        for mask in 0_u16..=255 {
            let mask = mask as u8;
            assert_eq!(autotile_variant(AutotileMode::None, mask), 0);
            assert_eq!(autotile_variant(AutotileMode::Full256, mask), mask as u16);
            seen_full.insert(autotile_variant(AutotileMode::Full256, mask));
            let blob = autotile_variant(AutotileMode::Blob47, mask);
            assert!(blob < 47, "blob variant {blob} out of range");
            assert_eq!(blob, blob47_variant(mask));
            assert_eq!(blob47_variant(blob47_reduce(mask)), blob);
            seen_blob.insert(blob);
        }
        assert_eq!(seen_full.len(), 256);
        assert_eq!(
            seen_blob.len(),
            47,
            "Blob47 must produce exactly 47 variants"
        );
        // Corner bits are ignored unless both adjacent orthogonal sides exist.
        assert_eq!(blob47_reduce(2), 0); // lone NE corner
        assert_eq!(blob47_reduce(1 | 2), 1); // N alone cannot support NE corner
        assert_eq!(blob47_reduce(1 | 2 | 4), 1 | 2 | 4); // N+E supports NE corner
        assert_eq!(
            blob47_table(),
            (0u16..=255)
                .map(|m| blob47_variant(m as u8))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn condition_catalogue_covers_every_variant_and_is_shared() {
        let catalogue = condition_catalogue();
        let ids: Vec<&str> = catalogue.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "grounded", "airborne", "moving", "idle", "jumping", "falling", "always",
                "keyDown", "onEvent"
            ]
        );
        assert!(catalogue
            .iter()
            .all(|entry| !entry.label_fa.is_empty() && !entry.label_en.is_empty()));
    }

    #[test]
    fn animation_crossfade_blend_round_trips_and_defaults_to_snap() {
        let mut project = sample_project();
        let asset_id = project.assets[0].id;
        let id = project.allocate_id();
        project.animations.push(Animation {
            id,
            name: "Fade".into(),
            asset: asset_id,
            frames: vec![0],
            fps: 8.0,
            loop_mode: LoopMode::Loop,
            blend: AnimationBlend::Crossfade,
            events: Vec::new(),
        });
        project.validate().unwrap();
        let text = serialize_project(&project).unwrap();
        assert!(text.contains("\"blend\": \"crossfade\""));
        assert_eq!(deserialize_project(&text).unwrap(), project);

        let snap = Animation {
            blend: AnimationBlend::Snap,
            ..project.animations[0].clone()
        };
        let snap_json = serde_json::to_string(&snap).unwrap();
        assert!(!snap_json.contains("blend"), "snap is the omitted default");
    }

    #[test]
    fn field_get_set_round_trips() {
        let mut component = Component::Transform(Transform::default());
        let old = component.get_field("x").unwrap();
        assert_eq!(old, FieldValue::Number(0.0));
        component.set_field("x", &FieldValue::Number(42.5)).unwrap();
        assert_eq!(component.get_field("x").unwrap(), FieldValue::Number(42.5));
        assert!(matches!(
            component.set_field("nope", &FieldValue::Number(1.0)),
            Err(FieldError::UnknownField { .. })
        ));
        assert!(matches!(
            component.set_field("x", &FieldValue::Bool(true)),
            Err(FieldError::TypeMismatch { .. })
        ));
    }

    #[test]
    fn stage25_enemy_ai_and_boss_validation_bounds() {
        let mut project = sample_project();
        let entity_id = project.scenes[0].entities[0].id;
        let projectile_id = project.allocate_id();
        let mut projectile = Entity::new(projectile_id, "Bolt", Transform::default());
        projectile.components.push(Component::Body(Body::default()));
        project.scenes[0].entities.push(projectile);
        let entity = &mut project.scenes[0].entities[0];
        entity.components.push(Component::EnemyAi(EnemyAi {
            preset: AiPreset::Chase,
            projectile: Some(projectile_id),
            waypoints: vec![AiWaypoint { x: 10.0, y: 20.0 }],
            ..EnemyAi::default()
        }));
        entity.components.push(Component::BossPattern(BossPattern {
            phases: vec![
                BossPhase {
                    name: "One".into(),
                    hp_ratio: 1.0,
                    interval_ticks: 30,
                    cards: Vec::new(),
                },
                BossPhase {
                    name: "Two".into(),
                    hp_ratio: 0.5,
                    interval_ticks: 20,
                    cards: Vec::new(),
                },
            ],
        }));
        project.validate().unwrap();

        // Global difficulty bounds.
        let mut bad = project.clone();
        bad.difficulty = 3.5;
        assert!(matches!(
            bad.validate(),
            Err(ValidationError::InvalidComponent { .. })
        ));
        let mut bad = project.clone();
        bad.difficulty = f32::NAN;
        assert!(bad.validate().is_err());

        // EnemyAi bounds and referential integrity.
        let mutations: [fn(&mut EnemyAi); 9] = [
            |ai: &mut EnemyAi| ai.perception_radius = -1.0,
            |ai: &mut EnemyAi| ai.speed = 5000.0,
            |ai: &mut EnemyAi| ai.difficulty = 0.1,
            |ai: &mut EnemyAi| ai.attack_range = 900.0,
            |ai: &mut EnemyAi| ai.attack_cooldown_ticks = 0,
            |ai: &mut EnemyAi| ai.projectile_speed = 5000.0,
            |ai: &mut EnemyAi| ai.projectile = Some(Id(9999)),
            |ai: &mut EnemyAi| ai.waypoints = vec![AiWaypoint { x: 0.0, y: 0.0 }; 17],
            |ai: &mut EnemyAi| {
                ai.waypoints = vec![AiWaypoint {
                    x: f32::INFINITY,
                    y: 0.0,
                }]
            },
        ];
        for mutate in mutations {
            let mut bad = project.clone();
            match bad.scenes[0].entities[0]
                .components
                .iter_mut()
                .find(|component| matches!(component, Component::EnemyAi(_)))
                .unwrap()
            {
                Component::EnemyAi(ai) => mutate(ai),
                _ => unreachable!(),
            }
            assert!(bad.validate().is_err(), "invalid EnemyAi must be rejected");
        }

        // BossPattern needs 1..=6 phases with strictly descending hp ratios.
        for phases in [
            Vec::new(),
            vec![BossPhase::default(); 7],
            vec![
                BossPhase {
                    name: "Low".into(),
                    hp_ratio: 0.4,
                    ..BossPhase::default()
                },
                BossPhase {
                    name: "High".into(),
                    hp_ratio: 0.8,
                    ..BossPhase::default()
                },
            ],
            vec![BossPhase {
                name: "  ".into(),
                hp_ratio: 1.0,
                ..BossPhase::default()
            }],
            vec![BossPhase {
                name: "Bad".into(),
                hp_ratio: 1.5,
                ..BossPhase::default()
            }],
        ] {
            let mut bad = project.clone();
            match bad.scenes[0].entities[0]
                .components
                .iter_mut()
                .find(|component| matches!(component, Component::BossPattern(_)))
                .unwrap()
            {
                Component::BossPattern(pattern) => pattern.phases = phases,
                _ => unreachable!(),
            }
            assert!(
                bad.validate().is_err(),
                "invalid BossPattern must be rejected"
            );
        }
        let _ = entity_id;
    }

    #[test]
    fn stage25_enemy_ai_and_boss_defaults_are_backwards_compatible() {
        let project = sample_project();
        let mut value = serde_json::to_value(&project).unwrap();
        // Global difficulty defaults to 1.0 when omitted.
        value.as_object_mut().unwrap().remove("difficulty");
        let parsed: Project = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.difficulty, 1.0);
        assert!(!serde_json::to_string(&project)
            .unwrap()
            .contains("\"difficulty\""));

        // New components accept missing optional/tuning fields with defaults.
        let ai: Component = serde_json::from_str(r#"{"type":"enemyAi","preset":"shoot"}"#).unwrap();
        let Component::EnemyAi(ai) = ai else {
            panic!("enemyAi component");
        };
        assert_eq!(ai.preset, AiPreset::Shoot);
        assert_eq!(ai.perception_radius, 180.0);
        assert_eq!(ai.speed, 60.0);
        assert_eq!(ai.difficulty, 1.0);
        assert_eq!(ai.attack_range, 32.0);
        assert_eq!(ai.attack_cooldown_ticks, 60);
        assert_eq!(ai.projectile_speed, 220.0);
        assert!(ai.line_of_sight);
        assert!(ai.waypoints.is_empty());

        let boss: Component = serde_json::from_str(
            r#"{"type":"bossPattern","phases":[{"name":"Start","hpRatio":1.0}]}"#,
        )
        .unwrap();
        let Component::BossPattern(boss) = boss else {
            panic!("bossPattern component");
        };
        assert_eq!(boss.phases.len(), 1);
        assert_eq!(boss.phases[0].interval_ticks, 45);
        assert!(boss.phases[0].cards.is_empty());

        assert_eq!(AiPreset::parse("flee"), Some(AiPreset::Flee));
        assert_eq!(AiPreset::parse("dance"), None);
        for preset in AiPreset::ALL {
            assert_eq!(AiPreset::parse(preset.as_str()), Some(preset));
        }
    }

    #[test]
    fn stage26_particle_weather_and_juice_defaults_validate() {
        let mut project = sample_project();
        let ai: Component =
            serde_json::from_str(r#"{"type":"particleEmitter","preset":"dust"}"#).unwrap();
        let Component::ParticleEmitter(emitter) = ai else {
            panic!("particleEmitter component");
        };
        assert_eq!(emitter.preset, ParticlePreset::Dust);
        assert_eq!(emitter.rate, 24.0);
        assert_eq!(emitter.lifetime, 0.8);
        assert_eq!(emitter.speed, 120.0);
        assert_eq!(emitter.spread, 360.0);
        assert_eq!(emitter.size, 4.0);
        assert_eq!(emitter.color, "#ffd166");
        assert!(emitter.active && emitter.visual_only);

        let weather: WeatherSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(weather.kind, WeatherKind::None);
        assert_eq!(weather.intensity, 0.6);
        assert_eq!(weather.wind, 0.0);

        project.scenes[0].entities[0]
            .components
            .push(Component::ParticleEmitter(emitter));
        project.scenes[0].weather = Some(WeatherSettings {
            kind: WeatherKind::Fireflies,
            intensity: 0.6,
            wind: 15.0,
        });
        project.validate().unwrap();
        let text = serialize_project(&project).unwrap();
        assert!(text.contains("\"particleEmitter\""));
        assert!(text.contains("\"weather\""));
        assert_eq!(deserialize_project(&text).unwrap(), project);

        // Weather bounds.
        for weather in [
            WeatherSettings {
                kind: WeatherKind::Rain,
                intensity: 1.5,
                wind: 0.0,
            },
            WeatherSettings {
                kind: WeatherKind::Rain,
                intensity: 0.5,
                wind: -800.0,
            },
        ] {
            let mut bad = project.clone();
            bad.scenes[0].weather = Some(weather);
            assert!(bad.validate().is_err());
        }
        // Emitter bounds.
        for mutate in [
            |e: &mut ParticleEmitter| e.rate = 600.0,
            |e: &mut ParticleEmitter| e.lifetime = 0.01,
            |e: &mut ParticleEmitter| e.speed = 2500.0,
            |e: &mut ParticleEmitter| e.spread = 361.0,
            |e: &mut ParticleEmitter| e.size = 0.2,
            |e: &mut ParticleEmitter| e.color = "gold".into(),
        ] {
            let mut bad = project.clone();
            match bad.scenes[0].entities[0]
                .components
                .iter_mut()
                .find(|component| matches!(component, Component::ParticleEmitter(_)))
                .unwrap()
            {
                Component::ParticleEmitter(emitter) => mutate(emitter),
                _ => unreachable!(),
            }
            assert!(bad.validate().is_err(), "invalid emitter must be rejected");
        }
        // New juice/burst action bounds inside a global behaviour.
        for action in [
            BehaviourAction::Burst {
                preset: ParticlePreset::Explosion,
                count: 0,
                speed: 100.0,
                lifetime: 0.5,
            },
            BehaviourAction::HitStop { ticks: 0 },
            BehaviourAction::Flash {
                color: "red".into(),
                duration_ticks: 5,
            },
            BehaviourAction::Squash {
                amount: 0.9,
                duration_ticks: 6,
            },
            BehaviourAction::TweenScale {
                scale_x: 0.01,
                scale_y: 1.0,
                duration: 0.2,
            },
            BehaviourAction::TweenOpacity {
                opacity: 1.5,
                duration: 0.2,
            },
        ] {
            let mut bad = project.clone();
            let id = bad.allocate_id();
            bad.behaviours.push(Behaviour {
                id,
                name: "Bad Juice".into(),
                owner: None,
                cards: vec![BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action,
                }],
                script: None,
            });
            assert!(bad.validate().is_err(), "invalid action must be rejected");
        }
    }
}
