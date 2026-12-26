//! Native simulation engine over compiled baked data.
//!
//! The same `RuntimeEngine` backs both the native determinism tests and the
//! browser-preview / exported-game WASM ABI. It owns deterministic behaviour
//! card interpretation (compiled instruction list) on top of `pixia-physics`.

use pixia_compiler::{
    compile_with_sizes, AssetSize, AtlasLayout, BakedBehaviour, BakedData, CompileError,
};
use pixia_ir::{
    BehaviourAction, BehaviourTrigger, BodyKind, Component, Id, Project, TileLayerKind,
    VariableValue,
};
use pixia_physics::{
    BodyConfig, MotorConfig, SimBodyKind, SimEntity, SimEvent, SimEventKind, Simulation,
    TileMapCollision, ALL_ACTIONS, DEFAULT_SEED, LAYER_TRIGGER,
};
use serde::{Deserialize, Serialize};

struct WorldParts {
    sim: Simulation,
    player_id: Option<Id>,
    entity_tags: Vec<(Id, Vec<String>)>,
    collectibles: Vec<Id>,
    health: Vec<(Id, f32, f32)>,
}

fn build_world(data: &BakedData, scene_index: usize, seed: u64) -> WorldParts {
    let mut entity_tags: Vec<(Id, Vec<String>)> = Vec::new();
    let mut collectibles: Vec<Id> = Vec::new();
    let mut health: Vec<(Id, f32, f32)> = Vec::new();
    let (width, height, entities, tilemap) = match data.scenes.get(scene_index) {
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
                let tags = entity
                    .components
                    .iter()
                    .find_map(|component| {
                        if let Component::Tag(tag) = component {
                            Some(tag.tags.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default();
                let is_collectible = entity
                    .components
                    .iter()
                    .any(|component| matches!(component, Component::Collectible(_)));
                if let Some(Component::Health(hp)) = entity
                    .components
                    .iter()
                    .find(|c| matches!(c, Component::Health(_)))
                {
                    health.push((entity.id, hp.current, hp.max));
                }
                if is_collectible {
                    collectibles.push(entity.id);
                }
                if !tags.is_empty() {
                    entity_tags.push((entity.id, tags.clone()));
                }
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
                if sim_entity.body.is_none()
                    && (is_collectible || tags.iter().any(|tag| tag == "goal"))
                {
                    sim_entity.body = Some(BodyConfig {
                        kind: SimBodyKind::Static,
                        width: 32.0,
                        height: 32.0,
                        offset_x: 0.0,
                        offset_y: 0.0,
                        layer: LAYER_TRIGGER,
                        mask: u32::MAX,
                        trigger: true,
                    });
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
    let player_id = entities
        .iter()
        .find(|entity| entity.is_player)
        .map(|entity| entity.id);
    WorldParts {
        sim: Simulation::new_with_tiles(width, height, entities, seed, tilemap),
        player_id,
        entity_tags,
        collectibles,
        health,
    }
}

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
    variables: Vec<VariableValue>,
    variable_ids: Vec<Id>,
    behaviours: Vec<BakedBehaviour>,
    player_id: Option<Id>,
    entity_tags: Vec<(Id, Vec<String>)>,
    collectibles: Vec<Id>,
    collected: Vec<Id>,
    health: Vec<(Id, f32, f32)>,
    destroyed: Vec<Id>,
    pending_deaths: Vec<Id>,
    input_mask: u32,
    prev_input_mask: u32,
    goal_reached: bool,
    changed_scene: Option<Id>,
    sound_serial: u32,
    last_sound: String,
    seed: u64,
    active_scene: usize,
    pending_scene: Option<usize>,
    patrol_directions: Vec<(Id, f32)>,
    damage_cooldown: u32,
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
        let WorldParts {
            sim,
            player_id,
            entity_tags,
            collectibles,
            health,
        } = build_world(&data, 0, seed);
        let variables: Vec<VariableValue> =
            data.variables.iter().map(|var| var.value.clone()).collect();
        let variable_ids: Vec<Id> = data.variables.iter().map(|var| var.id).collect();
        let behaviours = data.behaviours.clone();
        let mut engine = Self {
            sim,
            data,
            variables,
            variable_ids,
            behaviours,
            player_id,
            entity_tags,
            collectibles,
            collected: Vec::new(),
            health,
            destroyed: Vec::new(),
            pending_deaths: Vec::new(),
            input_mask: 0,
            prev_input_mask: 0,
            goal_reached: false,
            changed_scene: None,
            sound_serial: 0,
            last_sound: String::new(),
            seed,
            active_scene: 0,
            pending_scene: None,
            patrol_directions: Vec::new(),
            damage_cooldown: 0,
        };
        engine.run_rules(&BehaviourTrigger::OnStart, None, None, None);
        engine.flush_pending_deaths();
        // OnStart scene changes are recorded but do not replace the initial
        // world until a gameplay trigger changes scenes.
        engine.pending_scene = None;
        engine
    }

    pub fn set_input(&mut self, mask: u32) {
        self.input_mask = mask & ALL_ACTIONS;
        self.sim.set_input(mask);
    }

    pub fn step(&mut self) -> u32 {
        if self.damage_cooldown > 0 {
            self.damage_cooldown -= 1;
        }
        let previous = self.prev_input_mask;
        let current = self.input_mask;
        self.prev_input_mask = current;
        self.sim.step();
        let events: Vec<SimEvent> = self.sim.events().to_vec();
        for event in &events {
            self.process_event(*event);
        }
        let pressed = current & !previous;
        for (bit, name) in [
            (pixia_physics::ACTION_JUMP, "jump"),
            (pixia_physics::ACTION_LEFT, "left"),
            (pixia_physics::ACTION_RIGHT, "right"),
            (pixia_physics::ACTION_UP, "up"),
            (pixia_physics::ACTION_DOWN, "down"),
            (pixia_physics::ACTION_RUN, "run"),
        ] {
            if pressed & bit != 0 {
                self.run_rules(
                    &BehaviourTrigger::OnKeyPressed {
                        action: name.to_string(),
                    },
                    None,
                    None,
                    None,
                );
            }
        }
        self.run_rules(&BehaviourTrigger::OnUpdate, None, None, None);
        self.flush_pending_deaths();
        if let Some(scene_index) = self.pending_scene.take() {
            self.switch_scene(scene_index);
        }
        self.sim.tick_hash()
    }

    fn switch_scene(&mut self, scene_index: usize) {
        if scene_index >= self.data.scenes.len() {
            return;
        }
        let WorldParts {
            sim,
            player_id,
            entity_tags,
            collectibles,
            health,
        } = build_world(&self.data, scene_index, self.seed);
        self.sim = sim;
        self.player_id = player_id;
        self.entity_tags = entity_tags;
        self.collectibles = collectibles;
        self.health = health;
        self.active_scene = scene_index;
        self.collected.clear();
        self.destroyed.clear();
        self.pending_deaths.clear();
        self.patrol_directions.clear();
        self.goal_reached = false;
        self.input_mask = 0;
        self.prev_input_mask = 0;
        self.sim.set_input(0);
        self.damage_cooldown = 0;
        self.run_rules(&BehaviourTrigger::OnStart, None, None, None);
        self.flush_pending_deaths();
        self.pending_scene = None;
    }

    fn reverse_patrol(&mut self, id: Id) {
        if let Some((_, direction)) = self
            .patrol_directions
            .iter_mut()
            .find(|(entity, _)| *entity == id)
        {
            *direction = -*direction;
        }
    }

    fn process_event(&mut self, event: SimEvent) {
        match event.kind {
            SimEventKind::Wall => {
                self.reverse_patrol(event.entity);
            }
            SimEventKind::Hazard => {
                self.run_rules(
                    &BehaviourTrigger::OnCollide {
                        tag: "hazard".to_string(),
                    },
                    None,
                    Some(event.entity),
                    None,
                );
            }
            SimEventKind::Collision => {
                self.reverse_patrol(event.entity);
                self.reverse_patrol(event.other);
                let tags = self.tags_of(event.other);
                for tag in tags {
                    self.run_rules(
                        &BehaviourTrigger::OnCollide { tag },
                        None,
                        Some(event.entity),
                        Some(event.other),
                    );
                }
            }
            SimEventKind::TriggerEnter | SimEventKind::TriggerExit => {
                let enter = event.kind == SimEventKind::TriggerEnter;
                let pair = [event.entity, event.other];
                if enter {
                    for id in pair {
                        if self.collectibles.contains(&id) && !self.collected.contains(&id) {
                            self.collected.push(id);
                            let other = if id == event.entity {
                                event.other
                            } else {
                                event.entity
                            };
                            let allowed = [id, other];
                            self.run_rules(
                                &BehaviourTrigger::OnCollect,
                                Some(&allowed),
                                Some(id),
                                Some(other),
                            );
                            self.sim.hide_entity(id);
                        }
                    }
                }
                for id in pair {
                    if id.is_zero() {
                        continue;
                    }
                    let other = if id == pair[0] { pair[1] } else { pair[0] };
                    let tags = self.tags_of(id);
                    let allowed = [id, other];
                    for tag in tags {
                        let trigger = if enter {
                            BehaviourTrigger::OnTriggerEnter { tag }
                        } else {
                            BehaviourTrigger::OnTriggerExit { tag }
                        };
                        self.run_rules(&trigger, Some(&allowed), Some(id), Some(other));
                    }
                }
            }
            _ => {}
        }
    }

    fn tags_of(&self, id: Id) -> Vec<String> {
        self.entity_tags
            .iter()
            .find(|(entity, _)| *entity == id)
            .map(|(_, tags)| tags.clone())
            .unwrap_or_default()
    }

    fn run_rules(
        &mut self,
        trigger: &BehaviourTrigger,
        owners: Option<&[Id]>,
        event_entity: Option<Id>,
        event_other: Option<Id>,
    ) {
        let behaviours = std::mem::take(&mut self.behaviours);
        for behaviour in &behaviours {
            if let Some(allowed) = owners {
                if let Some(owner) = behaviour.owner {
                    if !allowed.contains(&owner) {
                        continue;
                    }
                }
            }
            for rule in &behaviour.rules {
                if rule.trigger == *trigger {
                    self.apply_action(behaviour.owner, &rule.action, event_entity, event_other);
                }
            }
        }
        self.behaviours = behaviours;
    }

    fn apply_action(
        &mut self,
        owner: Option<Id>,
        action: &BehaviourAction,
        event_entity: Option<Id>,
        _event_other: Option<Id>,
    ) {
        match action {
            BehaviourAction::MoveWithKeys { speed } => {
                if let Some(id) = owner.or(self.player_id) {
                    self.sim.set_motor_speed(id, *speed);
                }
            }
            BehaviourAction::Jump { power } => {
                if let Some(id) = owner.or(self.player_id) {
                    self.sim.apply_jump(id, *power);
                }
            }
            BehaviourAction::AddToVariable { variable, amount } => {
                if let Some(index) = self.variable_ids.iter().position(|id| id == variable) {
                    if let Some(VariableValue::Number(value)) = self.variables.get_mut(index) {
                        *value += *amount;
                    }
                }
            }
            BehaviourAction::TakeDamage { amount } => {
                if self.damage_cooldown > 0 {
                    return;
                }
                let target = owner.or(self.player_id).or(event_entity);
                let mut died = None;
                if let Some(id) = target {
                    if let Some((_, hp, _)) = self.health.iter_mut().find(|(eid, _, _)| *eid == id)
                    {
                        let was_alive = *hp > 0.0;
                        *hp = (*hp - *amount).max(0.0);
                        if was_alive && *hp <= 0.0 {
                            died = Some(id);
                        }
                        self.damage_cooldown = 45;
                    }
                }
                if let Some(id) = died {
                    if !self.pending_deaths.contains(&id) {
                        self.pending_deaths.push(id);
                    }
                }
            }
            BehaviourAction::ChangeScene { scene } => {
                self.changed_scene = Some(*scene);
                if let Some(index) = self.data.scenes.iter().position(|item| item.id == *scene) {
                    self.pending_scene = Some(index);
                }
            }
            BehaviourAction::ReachGoal => {
                self.goal_reached = true;
            }
            BehaviourAction::PlaySound { clip, volume } => {
                if *volume > 0.0 {
                    self.sound_serial = self.sound_serial.wrapping_add(1);
                    self.last_sound = clip.clone();
                }
            }
            BehaviourAction::DestroySelf => {
                if let Some(id) = owner.or(event_entity) {
                    if !self.destroyed.contains(&id) {
                        self.destroyed.push(id);
                    }
                    self.sim.hide_entity(id);
                }
            }
            BehaviourAction::Patrol { speed } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                let mut direction = self
                    .patrol_directions
                    .iter()
                    .find(|(entity, _)| *entity == id)
                    .map(|(_, dir)| *dir)
                    .unwrap_or(-1.0);
                if let Some((x, y, width, height)) = self.sim.entity_bounds(id) {
                    let wall_x = if direction > 0.0 {
                        x + width + 2.0
                    } else {
                        x - 2.0
                    };
                    let foot_x = if direction > 0.0 {
                        x + width + 6.0
                    } else {
                        x - 6.0
                    };
                    let mid_y = y + height * 0.5;
                    let foot_y = y + height + 4.0;
                    if self.sim.is_solid_at(wall_x, mid_y) || !self.sim.is_solid_at(foot_x, foot_y)
                    {
                        direction = -direction;
                    }
                }
                if let Some((_, dir)) = self
                    .patrol_directions
                    .iter_mut()
                    .find(|(entity, _)| *entity == id)
                {
                    *dir = direction;
                } else {
                    self.patrol_directions.push((id, direction));
                }
                self.sim.set_velocity_x(id, direction * speed.max(0.0));
            }
        }
    }

    fn flush_pending_deaths(&mut self) {
        while !self.pending_deaths.is_empty() {
            let deaths = std::mem::take(&mut self.pending_deaths);
            for id in deaths {
                let allowed = [id];
                self.run_rules(
                    &BehaviourTrigger::OnHealthZero,
                    Some(&allowed),
                    Some(id),
                    None,
                );
            }
        }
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

    pub fn variable_count(&self) -> usize {
        self.variables.len()
    }

    pub fn variable_value(&self, index: usize) -> f64 {
        match self.variables.get(index) {
            Some(VariableValue::Number(value)) => f64::from(*value),
            Some(VariableValue::Bool(true)) => 1.0,
            _ => 0.0,
        }
    }

    pub fn goal_reached(&self) -> bool {
        self.goal_reached
    }

    pub fn changed_scene(&self) -> Option<Id> {
        self.changed_scene
    }

    pub fn sound_serial(&self) -> u32 {
        self.sound_serial
    }

    pub fn last_sound(&self) -> &str {
        &self.last_sound
    }

    pub fn last_sound_ptr(&self) -> *const u8 {
        self.last_sound.as_ptr()
    }

    pub fn last_sound_len(&self) -> usize {
        self.last_sound.len()
    }

    pub fn player_health(&self) -> f32 {
        self.player_id
            .and_then(|id| {
                self.health
                    .iter()
                    .find(|(entity, _, _)| *entity == id)
                    .map(|(_, hp, _)| *hp)
            })
            .unwrap_or(0.0)
    }

    pub fn player_max_health(&self) -> f32 {
        self.player_id
            .and_then(|id| {
                self.health
                    .iter()
                    .find(|(entity, _, _)| *entity == id)
                    .map(|(_, _, max)| *max)
            })
            .unwrap_or(0.0)
    }

    pub fn active_scene_index(&self) -> usize {
        self.active_scene
    }

    pub fn destroyed_count(&self) -> usize {
        self.destroyed.len()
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
    use pixia_ir::{
        Behaviour, BehaviourCard, Body, Collectible, Entity, Health, Scene, Tag, Transform,
        Variable,
    };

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
        assert_eq!(engine.variable_count(), 1);
        assert_eq!(engine.variable_value(0), 0.0);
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

    fn card_project() -> Project {
        let mut project = Project::new("Card Game");
        let scene_id = project.allocate_id();
        let variable_id = project.allocate_id();
        project.variables.push(Variable::global(
            variable_id,
            "coins",
            VariableValue::Number(0.0),
        ));
        let hero_id = project.allocate_id();
        let mut hero = Entity::new(hero_id, "Hero", Transform::default());
        hero.components.push(Component::Body(Body::default()));
        hero.components
            .push(Component::PlatformerMotor(Default::default()));
        hero.components.push(Component::Health(Health::default()));
        let coin_id = project.allocate_id();
        let mut coin = Entity::new(coin_id, "Coin", Transform::default());
        coin.components
            .push(Component::Collectible(Collectible::default()));
        coin.components.push(Component::Tag(Tag {
            tags: vec!["coin".into()],
        }));
        let goal_id = project.allocate_id();
        let mut goal = Entity::new(goal_id, "Goal", Transform::default());
        goal.components.push(Component::Tag(Tag {
            tags: vec!["goal".into()],
        }));
        let behaviour_id = project.allocate_id();
        project.behaviours.push(Behaviour {
            id: behaviour_id,
            name: "Rules".into(),
            owner: None,
            cards: vec![
                BehaviourCard {
                    trigger: BehaviourTrigger::OnCollect,
                    action: BehaviourAction::AddToVariable {
                        variable: variable_id,
                        amount: 1.0,
                    },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnTriggerEnter { tag: "goal".into() },
                    action: BehaviourAction::ReachGoal,
                },
            ],
        });
        let mut scene = Scene::new(scene_id, "Level");
        scene.entities.push(hero);
        scene.entities.push(coin);
        scene.entities.push(goal);
        project.scenes.push(scene);
        project
    }

    #[test]
    fn behaviour_cards_collect_coin_counter_and_goal_trigger() {
        let project = card_project();
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(7)).unwrap();
        engine.set_input(0);
        engine.step();
        engine.step();
        assert_eq!(engine.variable_value(0), 1.0);
        assert!(engine.goal_reached());
    }

    #[test]
    fn behaviour_start_key_damage_and_sound_actions_execute() {
        let mut project = Project::new("Behaviour lifecycle");
        let scene_id = project.allocate_id();
        let hero_id = project.allocate_id();
        let behaviour_id = project.allocate_id();
        let mut hero = Entity::new(hero_id, "Hero", Transform::default());
        hero.components.push(Component::Body(Body::default()));
        hero.components
            .push(Component::PlatformerMotor(Default::default()));
        hero.components.push(Component::Health(Health::default()));
        project.behaviours.push(Behaviour {
            id: behaviour_id,
            name: "Lifecycle".into(),
            owner: None,
            cards: vec![
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::TakeDamage { amount: 25.0 },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::PlaySound {
                        clip: "jump".into(),
                        volume: 0.5,
                    },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnUpdate,
                    action: BehaviourAction::MoveWithKeys { speed: 260.0 },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnKeyPressed {
                        action: "jump".into(),
                    },
                    action: BehaviourAction::Jump { power: 500.0 },
                },
                BehaviourCard {
                    trigger: BehaviourTrigger::OnStart,
                    action: BehaviourAction::ChangeScene { scene: scene_id },
                },
            ],
        });
        let mut scene = Scene::new(scene_id, "Level");
        scene.entities.push(hero);
        project.scenes.push(scene);
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(3)).unwrap();
        assert_eq!(engine.player_health(), 75.0);
        assert_eq!(engine.sound_serial(), 1);
        assert_eq!(engine.last_sound(), "jump");
        assert_eq!(engine.changed_scene(), Some(scene_id));
        engine.set_input(pixia_physics::ACTION_JUMP);
        engine.step();
        let entity = engine.sim.entities()[0];
        assert_eq!(entity.motor.unwrap().move_speed, 260.0);
        assert!(entity.vy < -400.0, "behaviour Jump should launch hero");
    }
}
