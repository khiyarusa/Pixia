//! Native simulation engine over compiled baked data.
//!
//! The same `RuntimeEngine` backs both the native determinism tests and the
//! browser-preview / exported-game WASM ABI.

use pixia_compiler::{compile_with_sizes, AssetSize, AtlasLayout, BakedData, CompileError};
use pixia_ir::{BodyKind, Component, Project, TileLayerKind};
use pixia_physics::{
    BodyConfig, MotorConfig, SimBodyKind, SimEntity, Simulation, TileMapCollision, DEFAULT_SEED,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledRuntime {
    pub data_json: String,
    pub atlas: AtlasLayout,
    pub data: BakedData,
}

#[derive(Debug, Clone)]
pub struct RuntimeEngine {
    sim: Simulation,
    data: BakedData,
}

impl RuntimeEngine {
    /// Compiles a validated project and initialises the deterministic world.
    pub fn compile_and_start(
        project: &Project,
        sizes: &[AssetSize],
        seed: Option<u64>,
    ) -> Result<(CompiledRuntime, RuntimeEngine), CompileError> {
        let bundle = compile_with_sizes(project, sizes)?;
        let compiled = CompiledRuntime {
            data_json: bundle.data_json,
            atlas: bundle.atlas,
            data: bundle.data.clone(),
        };
        let engine = Self::from_baked(bundle.data, seed.unwrap_or(DEFAULT_SEED));
        Ok((compiled, engine))
    }

    /// Builds a simulation from already-baked data.
    pub fn from_baked(data: BakedData, seed: u64) -> Self {
        let (width, height, entities, tilemap) = match data.scenes.first() {
            Some(scene) => {
                let has_motor = scene.entities.iter().any(|entity| {
                    entity
                        .components
                        .iter()
                        .any(|component| matches!(component, Component::PlatformerMotor(_)))
                });
                let mut has_sprite_player = false;
                let mut sim_entities: Vec<SimEntity> = Vec::with_capacity(scene.entities.len());
                for entity in &scene.entities {
                    let transform = entity.components.iter().find_map(|component| {
                        if let Component::Transform(transform) = component {
                            Some(transform.clone())
                        } else {
                            None
                        }
                    });
                    let Some(transform) = transform else {
                        continue;
                    };
                    let motor = entity.components.iter().find_map(|component| {
                        if let Component::PlatformerMotor(motor) = component {
                            Some(MotorConfig {
                                move_speed: motor.move_speed,
                                jump_power: motor.jump_power,
                                coyote_time: motor.coyote_time,
                                jump_buffer: motor.jump_buffer,
                                max_fall: motor.max_fall,
                                gravity: motor.gravity,
                                fall_multiplier: motor.fall_multiplier,
                                apex_hang: motor.apex_hang,
                                apex_threshold: motor.apex_threshold,
                                ground_accel: motor.ground_accel,
                                air_accel: motor.air_accel,
                                friction: motor.friction,
                            })
                        } else {
                            None
                        }
                    });
                    let body = entity.components.iter().find_map(|component| {
                        if let Component::Body(body) = component {
                            Some(BodyConfig {
                                kind: match body.kind {
                                    BodyKind::Static => SimBodyKind::Static,
                                    BodyKind::Kinematic => SimBodyKind::Kinematic,
                                    BodyKind::Dynamic => SimBodyKind::Dynamic,
                                },
                                width: body.width,
                                height: body.height,
                                offset_x: body.offset_x,
                                offset_y: body.offset_y,
                                layer: body.layer,
                                mask: body.mask,
                                trigger: body.trigger,
                            })
                        } else {
                            None
                        }
                    });
                    let has_sprite = entity
                        .components
                        .iter()
                        .any(|component| matches!(component, Component::Sprite(_)));
                    let mut sim_entity = SimEntity::new(
                        entity.id,
                        transform.x,
                        transform.y,
                        transform.rotation,
                        transform.scale_x,
                        transform.scale_y,
                    );
                    sim_entity.body = body;
                    sim_entity.motor = motor;
                    if motor.is_some() {
                        sim_entity.is_player = true;
                        if sim_entity.body.is_none() {
                            sim_entity.body = Some(BodyConfig::default());
                        }
                    } else if !has_motor && has_sprite && !has_sprite_player {
                        has_sprite_player = true;
                        sim_entity.is_player = true;
                        sim_entity.motor = Some(MotorConfig::default());
                        if sim_entity.body.is_none() {
                            sim_entity.body = Some(BodyConfig::default());
                        }
                    }
                    sim_entities.push(sim_entity);
                }
                let mut tilemap = TileMapCollision::new(
                    scene.width.ceil() as u32,
                    scene.height.ceil() as u32,
                    pixia_ir::DEFAULT_TILE_SIZE,
                );
                for layer in &scene.layers {
                    if matches!(layer.kind, TileLayerKind::Ground | TileLayerKind::Collision) {
                        for cell in &layer.cells {
                            tilemap.set_tile(cell.x, cell.y, cell.tile);
                        }
                    }
                }
                (scene.width, scene.height, sim_entities, tilemap)
            }
            None => (
                960.0,
                540.0,
                Vec::new(),
                TileMapCollision::new(960, 540, pixia_ir::DEFAULT_TILE_SIZE),
            ),
        };
        Self {
            sim: Simulation::new_with_tiles(width, height, entities, seed, tilemap),
            data,
        }
    }

    pub fn set_input(&mut self, mask: u32) {
        self.sim.set_input(mask);
    }

    pub fn step(&mut self) -> u32 {
        self.sim.step();
        self.sim.tick_hash()
    }

    pub fn tick_count(&self) -> u64 {
        self.sim.tick_count()
    }

    pub fn tick_hash(&self) -> u32 {
        self.sim.tick_hash()
    }

    pub fn entity_count(&self) -> usize {
        self.sim.entities().len()
    }

    pub fn state_ptr(&self) -> *const f32 {
        self.sim.state_floats().as_ptr()
    }

    pub fn state_len(&self) -> usize {
        self.sim.state_floats().len()
    }

    pub fn state_floats(&self) -> &[f32] {
        self.sim.state_floats()
    }

    pub fn data(&self) -> &BakedData {
        &self.data
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCompileRequest {
    pub project: Project,
    #[serde(default)]
    pub sizes: Vec<AssetSize>,
    #[serde(default)]
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeErrorInfo {
    pub code: String,
    pub message: String,
}

impl RuntimeErrorInfo {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCompileResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_json: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atlas: Option<AtlasLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tick_hz: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RuntimeErrorInfo>,
}

impl RuntimeCompileResponse {
    pub fn error(error: RuntimeErrorInfo) -> Self {
        Self {
            ok: false,
            data_json: None,
            atlas: None,
            tick_hz: None,
            error: Some(error),
        }
    }
}

/// Helper used by the WASM exports: compile request → response + live engine.
pub fn handle_compile_request(
    request: RuntimeCompileRequest,
    slot: &mut Option<RuntimeEngine>,
) -> RuntimeCompileResponse {
    match RuntimeEngine::compile_and_start(&request.project, &request.sizes, request.seed) {
        Ok((compiled, engine)) => {
            *slot = Some(engine);
            RuntimeCompileResponse {
                ok: true,
                data_json: Some(compiled.data_json),
                atlas: Some(compiled.atlas),
                tick_hz: Some(pixia_physics::TICK_HZ),
                error: None,
            }
        }
        Err(error) => {
            let code = match error {
                CompileError::InvalidProject(_) => "validation",
                CompileError::Serialize(_) => "compile",
            };
            RuntimeCompileResponse::error(RuntimeErrorInfo::new(code, error.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::deserialize_project;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct TickFixture {
        seed: u64,
        asset_sizes: Vec<AssetSize>,
        inputs: Vec<u32>,
        expected_hash: u32,
        expected_tick_count: u64,
        expected_hero_x: f32,
        expected_hero_y: f32,
    }

    fn fixture_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    fn golden_project() -> Project {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../pixia-ir/tests/fixtures/project.v1.json");
        let text = std::fs::read_to_string(path).unwrap();
        deserialize_project(&text).unwrap()
    }

    #[test]
    fn engine_starts_with_player_and_entities_from_baked_scene() {
        let project = golden_project();
        let (_compiled, engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(1403657293)).unwrap();
        assert_eq!(engine.entity_count(), 2);
        assert_eq!(engine.tick_count(), 0);
        assert_eq!(engine.state_len(), 16);
    }

    #[test]
    fn native_tick_stream_matches_shared_determinism_fixture() {
        let fixture_text = std::fs::read_to_string(fixture_dir().join("tick_hash.json")).unwrap();
        let fixture: TickFixture = serde_json::from_str(&fixture_text).unwrap();
        let project = golden_project();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &fixture.asset_sizes, Some(fixture.seed))
                .unwrap();
        for input in &fixture.inputs {
            engine.set_input(*input);
            engine.step();
        }
        assert_eq!(engine.tick_count(), fixture.expected_tick_count);
        assert_eq!(engine.tick_hash(), fixture.expected_hash);
        assert_eq!(engine.tick_count(), fixture.inputs.len() as u64);
        let state = engine.state_floats();
        // State records follow scene entity order: Hero then Coin.
        assert!((state[1] - fixture.expected_hero_x).abs() < 0.001);
        assert!((state[2] - fixture.expected_hero_y).abs() < 0.001);
    }
}
