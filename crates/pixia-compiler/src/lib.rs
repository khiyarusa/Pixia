//! Compiler / codegen v0: validated IR → baked runtime data + atlas layout.
//!
//! Contract (docs/01, docs/04, docs/09):
//! - Validation runs before compile; invalid IR is a typed error, never output.
//! - Compilation is deterministic: same IR + same asset sizes ⇒ identical
//!   data JSON and atlas layout on every machine.
//! - The editor preview and HTML5 export consume the same compiled bundle.

use pixia_ir::{
    Animation, AudioSettings, AutotileMode, BehaviourAction, BehaviourTrigger, CameraSettings,
    Component, Entity, Id, Project, Scene, ScriptLanguage, StateMachine, TileCell, TileLayerKind,
    TilePropertiesEntry, UiScreen, ValidationError, VariableValue,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod ts_strip;
pub use ts_strip::{compile_script_source, strip_typescript};

pub const COMPILED_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_ATLAS_MAX_WIDTH: u32 = 1024;
pub const DEFAULT_ASSET_SIZE: u32 = 64;
pub const ATLAS_PADDING: u32 = 1;

/// Natural pixel size of one project asset, supplied by the UI image loader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetSize {
    pub id: Id,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtlasRect {
    pub asset_id: Id,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Deterministic single-atlas layout (basic shelf packer, stage 04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtlasLayout {
    pub width: u32,
    pub height: u32,
    pub rects: Vec<AtlasRect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedAsset {
    pub id: Id,
    pub name: String,
    pub path: String,
    pub licence: String,
    pub source: String,
    pub atlas: Option<AtlasRect>,
    pub frames: u32,
}

/// Maps tile ids used in TileCell to project sprite assets (basic palette v0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedTileAsset {
    pub tile: u16,
    pub asset_id: Id,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedLayer {
    pub id: Id,
    pub name: String,
    pub kind: TileLayerKind,
    pub tile_size: u32,
    pub visible: bool,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "one")]
    pub parallax_x: f32,
    #[serde(default = "one")]
    pub parallax_y: f32,
    #[serde(default)]
    pub autotile: AutotileMode,
    pub cells: Vec<TileCell>,
}

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedEntity {
    pub id: Id,
    pub name: String,
    pub components: Vec<Component>,
}

impl From<&Entity> for BakedEntity {
    fn from(entity: &Entity) -> Self {
        Self {
            id: entity.id,
            name: entity.name.clone(),
            components: entity.components.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedScene {
    pub id: Id,
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub background: Option<String>,
    pub layers: Vec<BakedLayer>,
    pub entities: Vec<BakedEntity>,
    #[serde(default)]
    pub camera: CameraSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<pixia_ir::Room>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub y_sort: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_minimap: bool,
    /// True when the scene has a `RunnerMotor` player (stage 21).
    #[serde(default, skip_serializing_if = "is_false")]
    pub runner: bool,
    /// Scene weather particle setting (stage 26).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<pixia_ir::WeatherSettings>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedVariable {
    pub id: Id,
    pub name: String,
    pub value: VariableValue,
    #[serde(default)]
    pub persistent: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedRule {
    pub trigger: BehaviourTrigger,
    pub action: BehaviourAction,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedScript {
    pub language: ScriptLanguage,
    /// Compiled runnable JavaScript (TypeScript subset already stripped).
    pub code: String,
    pub api_version: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedBehaviour {
    pub id: Id,
    pub name: String,
    pub owner: Option<Id>,
    pub rules: Vec<BakedRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<BakedScript>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BakedData {
    pub schema_version: u32,
    pub project_name: String,
    pub pixia_version: String,
    #[serde(default = "default_game_api_version")]
    pub game_api_version: u32,
    pub tick_hz: u32,
    pub scenes: Vec<BakedScene>,
    pub assets: Vec<BakedAsset>,
    pub tile_assets: Vec<BakedTileAsset>,
    #[serde(default)]
    pub variables: Vec<BakedVariable>,
    #[serde(default)]
    pub behaviours: Vec<BakedBehaviour>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<Animation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub state_machines: Vec<StateMachine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tile_properties: Vec<TilePropertiesEntry>,
    #[serde(default)]
    pub audio: AudioSettings,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ui_screens: Vec<UiScreen>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runner_chunks: Vec<pixia_ir::RunnerChunk>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shooter_waves: Vec<pixia_ir::ShooterWave>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shooter_boss: Option<pixia_ir::ShooterBoss>,
    #[serde(default = "default_difficulty")]
    pub difficulty: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogues: Vec<pixia_ir::Dialogue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quests: Vec<pixia_ir::Quest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<pixia_ir::ItemDef>,
    #[serde(default)]
    pub persistence: pixia_ir::PersistenceSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_map: Option<pixia_ir::LevelMap>,
    #[serde(default = "pixia_ir::MobileSettings::default")]
    pub mobile: pixia_ir::MobileSettings,
    #[serde(default = "pixia_ir::default_touch_controls")]
    pub touch_controls: Vec<pixia_ir::TouchControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strings: Vec<pixia_ir::LocaleEntry>,
}

fn default_difficulty() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeBundle {
    pub schema_version: u32,
    pub project_name: String,
    pub scene_count: usize,
    pub tick_hz: u32,
    pub data: BakedData,
    pub data_json: String,
    pub atlas: AtlasLayout,
}

#[derive(Debug, thiserror::Error)]
pub enum CompileError {
    #[error("project validation failed: {0}")]
    InvalidProject(#[from] ValidationError),
    #[error("failed to serialize compiled bundle: {0}")]
    Serialize(String),
    #[error("script error: {0}")]
    InvalidScript(String),
    #[error("runner chunk is unreachable: {0}")]
    UnreachableRunnerChunk(String),
}

fn default_game_api_version() -> u32 {
    pixia_ir::GAME_API_VERSION
}

/// Basic palette v0: maps tile ids to the bundled CC0 tile images.
fn tile_asset_filename(tile: u16) -> Option<&'static str> {
    match tile {
        1 => Some("tile-grass.png"),
        2 => Some("tile-spikes.png"),
        3 => Some("tile-gem.png"),
        5 => Some("topdown-floor.png"),
        6 => Some("topdown-wall.png"),
        7 => Some("topdown-door.png"),
        8 => Some("puzzle-target.png"),
        9 => Some("puzzle-switch.png"),
        10 => Some("tile-spring.png"),
        11 => Some("tile-water.png"),
        12 => Some("tile-ladder.png"),
        13 => Some("tile-slope.png"),
        14 => Some("tile-slope.png"),
        _ => None,
    }
}

fn bake_scene(scene: &Scene) -> BakedScene {
    let runner = scene.entities.iter().any(|entity| {
        entity
            .components
            .iter()
            .any(|component| matches!(component, Component::RunnerMotor(_)))
    });
    BakedScene {
        id: scene.id,
        name: scene.name.clone(),
        width: scene.size.width as f32,
        height: scene.size.height as f32,
        background: scene.background.clone(),
        camera: scene.camera.clone(),
        music: scene.music,
        rooms: scene.rooms.clone(),
        y_sort: scene.y_sort,
        show_minimap: scene.show_minimap,
        runner,
        weather: scene.weather.clone(),
        layers: scene
            .layers
            .iter()
            .map(|layer| BakedLayer {
                id: layer.id,
                name: layer.name.clone(),
                kind: layer.kind,
                tile_size: layer.tile_size,
                visible: layer.visible,
                opacity: layer.opacity,
                locked: layer.locked,
                parallax_x: layer.parallax_x,
                parallax_y: layer.parallax_y,
                autotile: layer.autotile,
                cells: layer.iter_cells().collect(),
            })
            .collect(),
        entities: scene.entities.iter().map(BakedEntity::from).collect(),
    }
}

/// Deterministic shelf packer. Assets sorted by descending height, then width,
/// then id; rows wrap at max width; atlas dimensions are powers of two.
pub fn pack_atlas(project: &Project, sizes: &[AssetSize]) -> AtlasLayout {
    let mut items: Vec<(AssetSize, usize)> = project
        .assets
        .iter()
        .enumerate()
        .map(|(order, asset)| {
            let found = sizes.iter().find(|size| size.id == asset.id);
            let width = found.map_or(DEFAULT_ASSET_SIZE, |s| s.width.max(1));
            let height = found.map_or(DEFAULT_ASSET_SIZE, |s| s.height.max(1));
            (
                AssetSize {
                    id: asset.id,
                    width,
                    height,
                },
                order,
            )
        })
        .collect();
    items.sort_by(|a, b| {
        b.0.height
            .cmp(&a.0.height)
            .then_with(|| b.0.width.cmp(&a.0.width))
            .then_with(|| a.0.id.0.cmp(&b.0.id.0))
            .then_with(|| a.1.cmp(&b.1))
    });

    let max_row_width = items
        .iter()
        .map(|(item, _)| item.width + ATLAS_PADDING)
        .max()
        .unwrap_or(0);
    let atlas_max_width = DEFAULT_ATLAS_MAX_WIDTH.max(max_row_width);

    let mut rects: Vec<AtlasRect> = Vec::with_capacity(items.len());
    let mut cursor_x = ATLAS_PADDING;
    let mut cursor_y = ATLAS_PADDING;
    let mut row_height = 0_u32;
    let mut used_width = 1_u32;
    let mut used_height = 1_u32;

    for (item, _) in items {
        if cursor_x > ATLAS_PADDING && cursor_x + item.width + ATLAS_PADDING > atlas_max_width {
            cursor_x = ATLAS_PADDING;
            cursor_y += row_height + ATLAS_PADDING;
            row_height = 0;
        }
        rects.push(AtlasRect {
            asset_id: item.id,
            x: cursor_x,
            y: cursor_y,
            width: item.width,
            height: item.height,
        });
        used_width = used_width.max(cursor_x + item.width + ATLAS_PADDING);
        used_height = used_height.max(cursor_y + item.height + ATLAS_PADDING);
        cursor_x += item.width + ATLAS_PADDING;
        row_height = row_height.max(item.height);
    }
    rects.sort_by_key(|rect| rect.asset_id.0);
    AtlasLayout {
        width: used_width.next_power_of_two().max(1),
        height: used_height.next_power_of_two().max(1),
        rects,
    }
}

fn compile_scripts(project: &Project) -> Result<BTreeMap<Id, BakedScript>, CompileError> {
    let mut scripts = BTreeMap::new();
    for behaviour in &project.behaviours {
        let Some(script) = &behaviour.script else {
            continue;
        };
        let code = compile_script_source(script.language, &script.source).map_err(|message| {
            CompileError::InvalidScript(format!("behaviour \"{}\": {message}", behaviour.name))
        })?;
        scripts.insert(
            behaviour.id,
            BakedScript {
                language: script.language,
                code,
                api_version: project.game_api_version,
            },
        );
    }
    Ok(scripts)
}

fn bake_data(
    project: &Project,
    atlas: &AtlasLayout,
    scripts: &BTreeMap<Id, BakedScript>,
) -> BakedData {
    let mut tile_assets = Vec::new();
    let mut used_tiles = std::collections::BTreeSet::new();
    for scene in &project.scenes {
        for layer in &scene.layers {
            for cell in layer.iter_cells() {
                if cell.tile != 0 {
                    used_tiles.insert(cell.tile);
                }
            }
        }
    }
    for tile in used_tiles {
        let Some(filename) = tile_asset_filename(tile) else {
            continue;
        };
        if let Some(asset) = project
            .assets
            .iter()
            .find(|asset| asset.path.ends_with(filename))
        {
            tile_assets.push(BakedTileAsset {
                tile,
                asset_id: asset.id,
            });
        }
    }
    BakedData {
        schema_version: COMPILED_SCHEMA_VERSION,
        project_name: project.name.clone(),
        pixia_version: project.pixia_version.clone(),
        game_api_version: project.game_api_version,
        tick_hz: pixia_physics::TICK_HZ,
        scenes: project.scenes.iter().map(bake_scene).collect(),
        assets: project
            .assets
            .iter()
            .map(|asset| BakedAsset {
                id: asset.id,
                name: asset.name.clone(),
                path: asset.path.clone(),
                licence: asset.licence.clone(),
                source: asset.source.clone(),
                atlas: atlas
                    .rects
                    .iter()
                    .find(|rect| rect.asset_id == asset.id)
                    .cloned(),
                frames: asset.frames.max(1),
            })
            .collect(),
        tile_assets,
        variables: project
            .variables
            .iter()
            .map(|variable| BakedVariable {
                id: variable.id,
                name: variable.name.clone(),
                value: variable.value.clone(),
                persistent: variable.persistent,
            })
            .collect(),
        behaviours: {
            let mut sorted: Vec<_> = project.behaviours.iter().collect();
            sorted.sort_by_key(|behaviour| behaviour.id.raw());
            sorted
                .into_iter()
                .map(|behaviour| BakedBehaviour {
                    id: behaviour.id,
                    name: behaviour.name.clone(),
                    owner: behaviour.owner,
                    rules: behaviour
                        .cards
                        .iter()
                        .map(|card| BakedRule {
                            trigger: card.trigger.clone(),
                            action: card.action.clone(),
                        })
                        .collect(),
                    script: scripts.get(&behaviour.id).cloned(),
                })
                .collect()
        },
        animations: {
            let mut sorted: Vec<_> = project.animations.to_vec();
            sorted.sort_by_key(|animation| animation.id.raw());
            sorted
        },
        state_machines: {
            let mut sorted: Vec<_> = project.state_machines.to_vec();
            sorted.sort_by_key(|machine| machine.id.raw());
            sorted
        },
        tile_properties: {
            let mut sorted = project.tile_properties.clone();
            sorted.sort_by_key(|entry| entry.tile);
            sorted
        },
        audio: project.audio.clone(),
        ui_screens: {
            let mut sorted = project.ui_screens.clone();
            sorted.sort_by_key(|screen| screen.id.raw());
            sorted
        },
        runner_chunks: project.runner_chunks.clone(),
        shooter_waves: project.shooter_waves.clone(),
        shooter_boss: project.shooter_boss.clone(),
        difficulty: project.difficulty,
        dialogues: sorted_by_id(&project.dialogues),
        quests: sorted_by_id(&project.quests),
        items: sorted_by_id(&project.items),
        persistence: project.persistence.clone(),
        mobile: project.mobile.clone(),
        touch_controls: project.touch_controls.clone(),
        strings: project.strings.clone(),
        level_map: project.level_map.clone(),
    }
}

fn sorted_by_id<T: Clone + HasId>(items: &[T]) -> Vec<T> {
    let mut sorted: Vec<T> = items.to_vec();
    sorted.sort_by_key(|item| item.id().raw());
    sorted
}

trait HasId {
    fn id(&self) -> pixia_ir::Id;
}

impl HasId for pixia_ir::Dialogue {
    fn id(&self) -> pixia_ir::Id {
        self.id
    }
}

impl HasId for pixia_ir::Quest {
    fn id(&self) -> pixia_ir::Id {
        self.id
    }
}

impl HasId for pixia_ir::ItemDef {
    fn id(&self) -> pixia_ir::Id {
        self.id
    }
}

/// Validates and compiles a project using default asset sizes.
///
/// Requires: none. Ensures: on `Ok`, tick_hz == 60 and deterministic output;
/// on `Err`, nothing was emitted.
pub fn compile(project: &Project) -> Result<RuntimeBundle, CompileError> {
    compile_with_sizes(project, &[])
}

/// Validates and compiles with real asset pixel sizes (atlas packing).
pub fn compile_with_sizes(
    project: &Project,
    sizes: &[AssetSize],
) -> Result<RuntimeBundle, CompileError> {
    project.validate()?;
    if !project.runner_chunks.is_empty() {
        let config = project
            .scenes
            .iter()
            .flat_map(|scene| scene.entities.iter())
            .flat_map(|entity| entity.components.iter())
            .find_map(|component| match component {
                Component::RunnerMotor(motor) => Some(pixia_physics::RunnerConfig {
                    base_speed: motor.base_speed,
                    max_speed: motor.max_speed,
                    speed_ramp: motor.speed_ramp,
                    jump_power: motor.jump_power,
                    gravity: motor.gravity,
                    slide_seconds: motor.slide_seconds,
                }),
                _ => None,
            })
            .unwrap_or_default();
        for chunk in &project.runner_chunks {
            pixia_physics::runner_chunk_reachable(chunk, &config)
                .map_err(CompileError::UnreachableRunnerChunk)?;
        }
    }
    let scripts = compile_scripts(project)?;
    let atlas = pack_atlas(project, sizes);
    let data = bake_data(project, &atlas, &scripts);
    let data_json =
        serde_json::to_string(&data).map_err(|e| CompileError::Serialize(e.to_string()))?;
    Ok(RuntimeBundle {
        schema_version: COMPILED_SCHEMA_VERSION,
        project_name: project.name.clone(),
        scene_count: project.scenes.len(),
        tick_hz: pixia_physics::TICK_HZ,
        data,
        data_json,
        atlas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::{Asset, AssetKind, Scene, TileLayer};

    fn sample_project() -> Project {
        let mut project = Project::new("Demo");
        let hero_id = project.allocate_id();
        project.assets.push(Asset {
            id: hero_id,
            name: "Hero".into(),
            kind: AssetKind::Sprite,
            path: "assets/hero.png".into(),
            source: "test".into(),
            licence: "CC0-1.0".into(),
            frames: 1,
        });
        let grass_id = project.allocate_id();
        project.assets.push(Asset {
            id: grass_id,
            name: "Grass".into(),
            kind: AssetKind::Sprite,
            path: "assets-cc0/kenney-match3/sprites/tiles/tile-grass.png".into(),
            source: "test".into(),
            licence: "CC0-1.0".into(),
            frames: 1,
        });
        let scene_id = project.allocate_id();
        let layer_id = project.allocate_id();
        let mut scene = Scene::new(scene_id, "Level");
        let mut layer = TileLayer::new(layer_id, "Ground", TileLayerKind::Ground);
        layer.set_tile(1, 1, 1);
        scene.layers.push(layer);
        project.scenes.push(scene);
        project
    }

    #[test]
    fn compiles_valid_project_deterministically() {
        let project = Project::new("Demo");
        let a = compile(&project).unwrap();
        let b = compile(&project).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.tick_hz, 60);
        assert_eq!(a.atlas.rects.len(), 0);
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

    #[test]
    fn bakes_tiles_entities_and_atlas_non_overlapping() {
        let project = sample_project();
        let sizes = vec![
            AssetSize {
                id: project.assets[0].id,
                width: 128,
                height: 128,
            },
            AssetSize {
                id: project.assets[1].id,
                width: 32,
                height: 32,
            },
        ];
        let bundle = compile_with_sizes(&project, &sizes).unwrap();
        let parsed: BakedData = serde_json::from_str(&bundle.data_json).unwrap();
        assert_eq!(parsed.scenes[0].layers[0].cells.len(), 1);
        assert_eq!(parsed.scenes[0].layers[0].cells[0].tile, 1);
        assert_eq!(parsed.tile_assets.len(), 1);
        assert_eq!(parsed.tile_assets[0].tile, 1);
        assert_eq!(parsed.tile_assets[0].asset_id, project.assets[1].id);
        assert_eq!(bundle.atlas.rects.len(), 2);
        assert!(bundle.atlas.width.is_power_of_two());
        assert!(bundle.atlas.height.is_power_of_two());
        let rects = &bundle.atlas.rects;
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x + a.width <= bundle.atlas.width);
            assert!(a.y + a.height <= bundle.atlas.height);
            for b in rects.iter().skip(i + 1) {
                let overlap = a.x < b.x + b.width
                    && b.x < a.x + a.width
                    && a.y < b.y + b.height
                    && b.y < a.y + a.height;
                assert!(!overlap, "atlas rects overlap");
            }
        }
        // Goldens: packer determinism across input order.
        let reversed: Vec<AssetSize> = sizes.iter().rev().cloned().collect();
        let bundle_rev = compile_with_sizes(&project, &reversed).unwrap();
        assert_eq!(bundle.atlas, bundle_rev.atlas);
        assert_eq!(bundle.data_json, bundle_rev.data_json);
    }

    #[test]
    fn compiles_behaviour_cards_into_instruction_list_and_variables() {
        use pixia_ir::{Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger};
        let mut project = sample_project();
        let var_id = project.allocate_id();
        project.variables.push(pixia_ir::Variable::global(
            var_id,
            "coins",
            pixia_ir::VariableValue::Number(0.0),
        ));
        let behaviour_id = project.allocate_id();
        project.behaviours.push(Behaviour {
            id: behaviour_id,
            name: "Collect coins".into(),
            owner: None,
            cards: vec![
                BehaviourCard {
                    trigger: BehaviourTrigger::OnCollect,
                    action: BehaviourAction::AddToVariable {
                        variable: var_id,
                        amount: 1.0,
                    },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnTriggerEnter { tag: "goal".into() },
                    action: BehaviourAction::ReachGoal,
                },
            ],

            script: None,
        });
        let bundle = compile(&project).unwrap();
        let parsed: BakedData = serde_json::from_str(&bundle.data_json).unwrap();
        assert_eq!(parsed.variables.len(), 1);
        assert_eq!(parsed.variables[0].name, "coins");
        assert_eq!(parsed.behaviours.len(), 1);
        assert_eq!(parsed.behaviours[0].rules.len(), 2);
        assert!(matches!(
            parsed.behaviours[0].rules[0].trigger,
            BehaviourTrigger::OnCollect
        ));
        assert!(matches!(
            parsed.behaviours[0].rules[1].action,
            BehaviourAction::ReachGoal
        ));
    }
}
