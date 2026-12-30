//! Native simulation engine over compiled baked data.
//!
//! The same `RuntimeEngine` backs both the native determinism tests and the
//! browser-preview / exported-game WASM ABI. It owns deterministic behaviour
//! card interpretation (compiled instruction list) on top of `pixia-physics`.

use pixia_compiler::{
    compile_with_sizes, AssetSize, AtlasLayout, BakedBehaviour, BakedData, CompileError,
};
use pixia_ir::{
    default_tile_properties, AiPreset, Animation, AnimationCondition, BehaviourAction,
    BehaviourTrigger, BodyKind, BossPhase, Component, DialogueCondition, DialogueEffect, Id,
    LoopMode, ParticlePreset, Project, TileLayerKind, TileProperties, VariableOp, VariableValue,
    WeatherKind, WeatherSettings,
};
use pixia_physics::{
    BodyConfig, BulletHit, BulletPool, CrumbleConfig, MotorConfig, PlatformConfig, PuzzleDef,
    PuzzleGame, RunnerConfig, ShooterTarget, SimBodyKind, SimEntity, SimEvent, SimEventKind,
    SimSaveState, Simulation, Team, TileMapCollision, TopDownConfig, ACTION_DOWN, ACTION_LEFT,
    ACTION_RIGHT, ACTION_UP, ALL_ACTIONS, DEFAULT_SEED, FIXED_DT, LAYER_TRIGGER, TILE_HAZARD,
    TILE_ICE, TILE_LADDER, TILE_ONE_WAY, TILE_SLOPE_LEFT, TILE_SLOPE_RIGHT, TILE_SOLID,
    TILE_SPRING, TILE_TRIGGER, TILE_WATER,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

struct WorldParts {
    sim: Simulation,
    player_id: Option<Id>,
    entity_tags: Vec<(Id, Vec<String>)>,
    collectibles: Vec<Id>,
    health: Vec<(Id, f32, f32)>,
}

fn health_fraction(health: &[(Id, f32, f32)], entity: Id) -> f32 {
    health
        .iter()
        .find(|(id, _, _)| *id == entity)
        .map(|(_, hp, max)| {
            if *max > 0.0 {
                (hp / max).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
        .unwrap_or(1.0)
}

fn active_boss_phase(phases: &[BossPhase], fraction: f32) -> usize {
    phases
        .iter()
        .rposition(|phase| fraction <= phase.hp_ratio + 1e-6)
        .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
fn spatial_query_player(
    ax: f32,
    ay: f32,
    radius: f32,
    head: &[i32],
    next: &[i32],
    cols: usize,
    rows: usize,
    player_node: i32,
    player_pos: (f32, f32),
) -> bool {
    let r = radius.max(0.0);
    if r <= 0.0 {
        return false;
    }
    let min_cx = ((ax - r) / AI_CELL_SIZE).floor() as i32;
    let max_cx = ((ax + r) / AI_CELL_SIZE).floor() as i32;
    let min_cy = ((ay - r) / AI_CELL_SIZE).floor() as i32;
    let max_cy = ((ay + r) / AI_CELL_SIZE).floor() as i32;
    let min_cx = min_cx.clamp(0, cols as i32 - 1);
    let max_cx = max_cx.clamp(0, cols as i32 - 1);
    let min_cy = min_cy.clamp(0, rows as i32 - 1);
    let max_cy = max_cy.clamp(0, rows as i32 - 1);
    let mut found = false;
    'cells: for cy in min_cy..=max_cy {
        for cx in min_cx..=max_cx {
            let mut node = head[(cy as usize) * cols + cx as usize];
            while node != -1 {
                if node == player_node {
                    found = true;
                    break 'cells;
                }
                node = next.get(node as usize).copied().unwrap_or(-1);
            }
        }
    }
    if !found {
        return false;
    }
    let dx = player_pos.0 - ax;
    let dy = player_pos.1 - ay;
    dx * dx + dy * dy <= r * r
}

fn line_of_sight_clear(sim: &Simulation, ax: f32, ay: f32, px: f32, py: f32) -> bool {
    let dx = px - ax;
    let dy = py - ay;
    let distance = (dx * dx + dy * dy).sqrt();
    if distance < 1e-3 {
        return true;
    }
    let steps = (distance / 8.0).ceil().clamp(1.0, 64.0) as i32;
    for step in 1..steps {
        let t = step as f32 / steps as f32;
        if sim.is_solid_at(ax + dx * t, ay + dy * t) {
            return false;
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn move_towards(
    topdown: bool,
    ax: f32,
    ay: f32,
    tx: f32,
    ty: f32,
    speed: f32,
    vx: &mut f32,
    vy: &mut f32,
) {
    let dx = tx - ax;
    let dy = ty - ay;
    if topdown {
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1e-4 {
            *vx = dx / len * speed;
            *vy = dy / len * speed;
        }
    } else {
        *vx = if dx > 0.5 {
            speed
        } else if dx < -0.5 {
            -speed
        } else {
            0.0
        };
        *vy = 0.0;
    }
}

fn properties_to_flags(properties: &TileProperties) -> u16 {
    let mut flags = 0_u16;
    if properties.one_way {
        flags |= TILE_ONE_WAY;
    } else if properties.solid {
        flags |= TILE_SOLID;
    }
    match properties.slope {
        pixia_ir::SlopeKind::None => {}
        pixia_ir::SlopeKind::UpRight => flags |= TILE_SLOPE_RIGHT,
        pixia_ir::SlopeKind::UpLeft => flags |= TILE_SLOPE_LEFT,
    }
    if properties.hazard {
        flags |= TILE_HAZARD;
    }
    if properties.trigger {
        flags |= TILE_TRIGGER;
    }
    if properties.ladder {
        flags |= TILE_LADDER;
    }
    if properties.ice {
        flags |= TILE_ICE;
    }
    if properties.spring {
        flags |= TILE_SPRING;
    }
    if properties.water {
        flags |= TILE_WATER;
    }
    flags
}

fn build_world(data: &BakedData, scene_index: usize, seed: u64) -> WorldParts {
    let mut entity_tags: Vec<(Id, Vec<String>)> = Vec::new();
    let mut collectibles: Vec<Id> = Vec::new();
    let mut health: Vec<(Id, f32, f32)> = Vec::new();
    let mut dormant_projectiles: Vec<Id> = Vec::new();
    let (width, height, entities, tilemap) = match data.scenes.get(scene_index) {
        Some(scene) => {
            let has_motor = scene.entities.iter().any(|entity| {
                entity.components.iter().any(|component| {
                    matches!(
                        component,
                        Component::PlatformerMotor(_)
                            | Component::TopDownMotor(_)
                            | Component::RunnerMotor(_)
                    )
                })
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
                let is_player2 = tags.iter().any(|tag| tag == "player2" || tag == "player_2");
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
                            wall_jump_power: motor.wall_jump_power,
                            wall_slide_speed: motor.wall_slide_speed,
                            dash_speed: motor.dash_speed,
                            dash_ticks: motor.dash_ticks,
                            dash_cooldown: motor.dash_cooldown,
                        })
                    } else {
                        None
                    }
                });
                let topdown = entity.components.iter().find_map(|component| {
                    if let Component::TopDownMotor(motor) = component {
                        Some(TopDownConfig {
                            move_speed: motor.move_speed,
                            acceleration: motor.acceleration,
                            friction: motor.friction,
                            push_strength: motor.push_strength,
                        })
                    } else {
                        None
                    }
                });
                let runner = entity.components.iter().find_map(|component| {
                    if let Component::RunnerMotor(motor) = component {
                        Some(RunnerConfig {
                            base_speed: motor.base_speed,
                            max_speed: motor.max_speed,
                            speed_ramp: motor.speed_ramp,
                            jump_power: motor.jump_power,
                            gravity: motor.gravity,
                            slide_seconds: motor.slide_seconds,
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
                let moving_platform = entity.components.iter().find_map(|component| {
                    if let Component::MovingPlatform(platform) = component {
                        Some(platform.clone())
                    } else {
                        None
                    }
                });
                let crumble = entity.components.iter().find_map(|component| {
                    if let Component::Crumble(crumble) = component {
                        Some(CrumbleConfig {
                            delay_ticks: crumble.delay_ticks,
                            respawn_ticks: crumble.respawn_ticks,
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
                let is_tagged_player = tags.iter().any(|tag| tag == "player");
                sim_entity.body = body;
                sim_entity.motor = motor.or_else(|| {
                    runner.map(|_| MotorConfig {
                        move_speed: 240.0,
                        jump_power: 640.0,
                        coyote_time: 0.1,
                        jump_buffer: 0.12,
                        max_fall: 900.0,
                        gravity: 1900.0,
                        fall_multiplier: 1.6,
                        apex_hang: 1.0,
                        apex_threshold: 0.0,
                        ground_accel: 2400.0,
                        air_accel: 1800.0,
                        friction: 2600.0,
                        ..MotorConfig::default()
                    })
                });
                sim_entity.topdown = topdown;
                sim_entity.runner = runner;
                if moving_platform.is_some() || crumble.is_some() {
                    let platform = moving_platform.unwrap_or_default();
                    sim_entity.platform = Some(PlatformConfig {
                        base_x: transform.x,
                        base_y: transform.y,
                        amplitude_x: platform.amplitude_x,
                        amplitude_y: platform.amplitude_y,
                        period_ticks: platform.period_ticks,
                        phase_ticks: platform.phase_ticks,
                    });
                    sim_entity.crumble = crumble;
                }
                if is_tagged_player
                    || is_player2
                    || runner.is_some()
                    || (motor.is_some() && topdown.is_none())
                {
                    sim_entity.is_player = true;
                    if is_player2 {
                        sim_entity.player_slot = 1;
                    }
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
                if tags
                    .iter()
                    .any(|tag| tag == "bullet" || tag == "projectile")
                {
                    dormant_projectiles.push(entity.id);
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
                        let properties = data
                            .tile_properties
                            .iter()
                            .find(|entry| entry.tile == cell.tile)
                            .map(|entry| entry.properties.clone())
                            .unwrap_or_else(|| default_tile_properties(cell.tile));
                        let flags = properties_to_flags(&properties);
                        tilemap.set_cell_full(
                            cell.x,
                            cell.y,
                            flags,
                            properties.conveyor,
                            properties.spring_power,
                        );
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
        .find(|entity| entity.is_player && entity.player_slot == 0)
        .or_else(|| entities.iter().find(|entity| entity.is_player))
        .map(|entity| entity.id);
    let runner_scene = data
        .scenes
        .get(scene_index)
        .map(|scene| scene.runner)
        .unwrap_or(false);
    let sim_width = if runner_scene {
        width.max(200_000.0)
    } else {
        width
    };
    let mut sim = Simulation::new_with_tiles(sim_width, height, entities, seed, tilemap);
    for id in dormant_projectiles {
        sim.hide_entity(id);
    }
    WorldParts {
        sim,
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
struct MachineRuntime {
    owner: Option<Id>,
    state_names: Vec<String>,
    state_anims: Vec<usize>,
    transitions: Vec<Vec<(usize, AnimationCondition)>>,
    initial: usize,
    current: usize,
    elapsed: u32,
    last_pos: Option<usize>,
    sheet_frame: u32,
}

fn action_bit(action: &str) -> u32 {
    match action {
        "left" => pixia_physics::ACTION_LEFT,
        "right" => pixia_physics::ACTION_RIGHT,
        "up" => pixia_physics::ACTION_UP,
        "down" => pixia_physics::ACTION_DOWN,
        "jump" => pixia_physics::ACTION_JUMP,
        "run" => pixia_physics::ACTION_RUN,
        _ => 0,
    }
}

fn animation_position(animation: &Animation, elapsed_ticks: u32) -> usize {
    let len = animation.frames.len();
    if len == 0 {
        return 0;
    }
    let fps = if animation.fps.is_finite() && animation.fps > 0.0 {
        animation.fps
    } else {
        8.0
    };
    let frame_ticks = ((60.0 / fps).round() as u32).max(1);
    let step = (elapsed_ticks / frame_ticks) as usize;
    match animation.loop_mode {
        LoopMode::Loop => step % len,
        LoopMode::Once => step.min(len - 1),
        LoopMode::PingPong => {
            if len == 1 {
                0
            } else {
                let period = 2 * (len - 1);
                let m = step % period;
                if m < len {
                    m
                } else {
                    period - m
                }
            }
        }
    }
}

fn eval_condition(
    condition: &AnimationCondition,
    entity: Option<&pixia_physics::SimEntity>,
    input_mask: u32,
    tick_events: &[String],
) -> bool {
    match condition {
        AnimationCondition::Grounded => entity.is_some_and(|e| e.is_grounded()),
        AnimationCondition::Airborne => entity.is_some_and(|e| !e.is_grounded()),
        AnimationCondition::Moving => entity.is_some_and(|e| e.is_grounded() && e.vx.abs() > 15.0),
        AnimationCondition::Idle => entity.is_some_and(|e| e.is_grounded() && e.vx.abs() <= 15.0),
        AnimationCondition::Jumping => entity.is_some_and(|e| e.vy < -30.0),
        AnimationCondition::Falling => entity.is_some_and(|e| e.vy > 40.0),
        AnimationCondition::Always => true,
        AnimationCondition::KeyDown { action } => {
            let bit = action_bit(action);
            bit != 0 && input_mask & bit != 0
        }
        AnimationCondition::OnEvent { tag } => tick_events.iter().any(|event| event == tag),
    }
}

const CAMERA_VIEW_WIDTH: f32 = 960.0;
const CAMERA_VIEW_HEIGHT: f32 = 540.0;

fn entity_center(entity: &SimEntity) -> (f32, f32) {
    let width = entity.body.map_or(32.0, |body| body.width);
    let height = entity.body.map_or(32.0, |body| body.height);
    let cx = entity.x + entity.body.map_or(0.0, |body| body.offset_x) + width * 0.5;
    let cy = entity.y + entity.body.map_or(0.0, |body| body.offset_y) + height * 0.5;
    (cx, cy)
}

#[derive(Debug, Clone)]
struct PanRuntime {
    from_x: f32,
    from_y: f32,
    to_x: f32,
    to_y: f32,
    elapsed: u32,
    total: u32,
}

#[derive(Debug, Clone)]
struct ZoomTween {
    from: f32,
    to: f32,
    elapsed: u32,
    total: u32,
}

#[derive(Debug, Clone)]
struct CameraRuntime {
    x: f32,
    y: f32,
    zoom: f32,
    trauma: f32,
    shake_x: f32,
    shake_y: f32,
    shake_decay_override: Option<f32>,
    pan: Option<PanRuntime>,
    zoom_tween: Option<ZoomTween>,
    zoom_override: Option<f32>,
    follow_override: Option<Id>,
}

impl Default for CameraRuntime {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            trauma: 0.0,
            shake_x: 0.0,
            shake_y: 0.0,
            shake_decay_override: None,
            pan: None,
            zoom_tween: None,
            zoom_override: None,
            follow_override: None,
        }
    }
}

#[derive(Debug, Clone)]
struct PendingAction {
    owner: Option<Id>,
    event_entity: Option<Id>,
    action: BehaviourAction,
    execute_tick: u64,
}

const MAX_PARTICLES: usize = 2048;
const PARTICLE_STRIDE: usize = 7;
const FX_STRIDE: usize = 5;

#[derive(Debug, Clone, Copy, Default)]
struct ParticleSlot {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    r: f32,
    g: f32,
    b: f32,
    gravity: f32,
    drag: f32,
}

#[derive(Debug, Clone)]
struct FxEmitterRuntime {
    entity: Id,
    preset: ParticlePreset,
    rate: f32,
    lifetime: f32,
    speed: f32,
    spread: f32,
    size: f32,
    color: [f32; 3],
    active: bool,
    accum: f32,
}

#[derive(Debug, Clone, Copy)]
struct FlashRuntime {
    entity: Id,
    color: [f32; 3],
    remaining: u32,
    total: u32,
}

#[derive(Debug, Clone, Copy)]
struct OpacityTweenRuntime {
    entity: Id,
    from: f32,
    to: f32,
    elapsed: u32,
    total: u32,
}

#[derive(Debug, Clone, Copy)]
struct ScaleTweenRuntime {
    entity: Id,
    from_x: f32,
    from_y: f32,
    to_x: f32,
    to_y: f32,
    elapsed: u32,
    total: u32,
}

#[derive(Debug, Clone, Copy)]
struct SquashRuntime {
    entity: Id,
    base_x: f32,
    base_y: f32,
    amount: f32,
    elapsed: u32,
    total: u32,
}

fn hex_rgb(value: &str) -> [f32; 3] {
    if value.len() == 7 && value.starts_with('#') {
        let parse = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&value[range], 16).unwrap_or(255) as f32 / 255.0
        };
        return [parse(1..3), parse(3..5), parse(5..7)];
    }
    [1.0, 1.0, 1.0]
}

fn preset_rgb(preset: ParticlePreset) -> [f32; 3] {
    match preset {
        ParticlePreset::Explosion => [1.0, 0.58, 0.2],
        ParticlePreset::Sparkle => [1.0, 0.82, 0.36],
        ParticlePreset::Dust => [0.78, 0.82, 0.9],
        ParticlePreset::Rain => [0.48, 0.72, 1.0],
        ParticlePreset::Snow => [0.95, 0.98, 1.0],
        ParticlePreset::Fireflies => [0.72, 1.0, 0.45],
    }
}

const AI_STAGGER: u64 = 4;
const AI_CELL_SIZE: f32 = 128.0;

#[derive(Debug, Clone)]
struct AiAgentRuntime {
    entity: Id,
    preset: AiPreset,
    perception_radius: f32,
    speed: f32,
    difficulty: f32,
    attack_range: f32,
    attack_cooldown: u32,
    projectile_speed: f32,
    line_of_sight: bool,
    projectile: Option<Id>,
    waypoints: Vec<(f32, f32)>,
    home_x: f32,
    home_y: f32,
    waypoint_index: usize,
    waypoint_forward: bool,
    direction: f32,
    cached_vx: f32,
    cached_vy: f32,
    next_attack_tick: u64,
    leap_until_tick: u64,
    seen: bool,
}

#[derive(Debug, Clone)]
struct BossRuntime {
    entity: Id,
    phases: Vec<BossPhase>,
    phase: usize,
    cursor: usize,
    next_tick: u64,
}

#[derive(Debug, Clone)]
struct TweenRuntime {
    entity: Id,
    from_x: f32,
    from_y: f32,
    to_x: f32,
    to_y: f32,
    elapsed: u32,
    total: u32,
}

#[derive(Debug, Clone)]
struct EmitterRuntime {
    id: Id,
    clip: String,
    volume: f32,
    looping: bool,
    spatial: bool,
    pan: f32,
    out_volume: f32,
}

/// Trigger delivered to the sandboxed direct-code worker (stage 19).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptTriggerEvent {
    pub behaviour: Id,
    pub trigger: BehaviourTrigger,
    #[serde(default)]
    pub entity: Option<Id>,
    #[serde(default)]
    pub other: Option<Id>,
    pub tick: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScriptActionRequest {
    behaviour: Id,
    action: BehaviourAction,
}

#[derive(Debug, Clone)]
struct RunnerPiece {
    entity: Id,
    /// 0 = ground, 1 = hazard, 2 = slide bar, 3 = coin.
    kind: u8,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scored: bool,
}

/// Grid puzzle tile ids (stage 22): 6 wall, 8 target, 9 switch, 5 floor.
const PUZZLE_TILE_WALL: u16 = 6;
const PUZZLE_TILE_TARGET: u16 = 8;
const PUZZLE_TILE_SWITCH: u16 = 9;
const PUZZLE_CELL: f32 = 32.0;

/// Extracts a grid puzzle definition from a baked scene (tile layer + tagged
/// actor/blocks/doors). Public so solver tests can validate template levels.
pub fn extract_puzzle_def(scene: &pixia_compiler::BakedScene) -> Option<PuzzleDef> {
    let width = (scene.width / PUZZLE_CELL).round() as i32;
    let height = (scene.height / PUZZLE_CELL).round() as i32;
    if width <= 0 || height <= 0 || width > 64 || height > 64 {
        return None;
    }
    let (w, h) = (width as usize, height as usize);
    let mut def = PuzzleDef {
        width: w,
        height: h,
        walls: vec![false; w * h],
        targets: vec![false; w * h],
        switches: vec![false; w * h],
        doors: vec![false; w * h],
        player: (0, 0),
        blocks: Vec::new(),
    };
    let mut has_actor = false;
    for entity in &scene.entities {
        let Some(transform) = entity.components.iter().find_map(|component| {
            if let Component::Transform(transform) = component {
                Some(transform)
            } else {
                None
            }
        }) else {
            continue;
        };
        let cx = (transform.x / PUZZLE_CELL).floor() as i32;
        let cy = (transform.y / PUZZLE_CELL).floor() as i32;
        if entity
            .components
            .iter()
            .any(|component| matches!(component, Component::GridMotor(_)))
        {
            def.player = (cx, cy);
            has_actor = true;
        }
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
        if tags.iter().any(|tag| tag == "puzzleBlock") {
            def.blocks.push((cx, cy));
        }
        if tags.iter().any(|tag| tag == "puzzleDoor") {
            if let Some(index) = def.idx(cx, cy) {
                def.doors[index] = true;
            }
        }
    }
    if !has_actor {
        return None;
    }
    for layer in &scene.layers {
        if layer.kind == TileLayerKind::Collision {
            continue;
        }
        for cell in &layer.cells {
            let Some(index) = def.idx(cell.x as i32, cell.y as i32) else {
                continue;
            };
            match cell.tile {
                PUZZLE_TILE_WALL => def.walls[index] = true,
                PUZZLE_TILE_TARGET => def.targets[index] = true,
                PUZZLE_TILE_SWITCH => def.switches[index] = true,
                _ => {}
            }
        }
    }
    Some(def)
}

#[derive(Debug, Clone)]
struct PuzzleRuntime {
    game: PuzzleGame,
    player_entity: Id,
    block_entities: Vec<Id>,
    door_entities: Vec<(usize, Id)>,
    par_moves: u32,
    win_delay: u32,
    level_index: usize,
    moves_idx: Option<usize>,
    stars_idx: Option<usize>,
    star_vars: Vec<Option<usize>>,
    block_on_target: Vec<bool>,
}

#[derive(Debug, Clone)]
struct ShooterEnemy {
    entity: Id,
    active: bool,
    hp: f32,
    speed: f32,
    fire_ticks: u32,
    fire_cd: u32,
    flash: u32,
}

#[derive(Debug, Clone)]
struct ShooterBossRuntime {
    entity: Id,
    active: bool,
    hp: f32,
    max_hp: f32,
    phase: u8,
    fire_cd: u32,
    pattern: u32,
    flash: u32,
}

#[derive(Debug, Clone)]
struct ShooterPickup {
    entity: Id,
    kind: u8,
    active: bool,
}

#[derive(Debug, Clone)]
struct ShooterRuntime {
    player: Id,
    arena_w: f32,
    arena_h: f32,
    enemies: Vec<ShooterEnemy>,
    boss: Option<ShooterBossRuntime>,
    pickups: Vec<ShooterPickup>,
    bullet_visuals: Vec<Id>,
    bullets: BulletPool,
    targets: Vec<ShooterTarget>,
    pending_hits: Vec<BulletHit>,
    wave_index: usize,
    spawned_in_wave: u32,
    spawn_cd: u32,
    intermission: u32,
    /// 0 intermission, 1 wave, 2 boss intro, 3 boss, 4 victory.
    phase: u8,
    player_fire_cd: u32,
    player_invuln: u32,
    player_knock_x: f32,
    player_knock_y: f32,
    weapon_level: u32,
    weapon_ticks: u32,
    hit_stop: u32,
    victory_delay: u32,
    boss_age: u32,
    score: f32,
    score_idx: Option<usize>,
    wave_idx: Option<usize>,
    boss_phase_idx: Option<usize>,
    weapon_idx: Option<usize>,
}

const SHOOTER_SPAWNS: [(f32, f32); 12] = [
    (80.0, 84.0),
    (480.0, 64.0),
    (848.0, 84.0),
    (880.0, 272.0),
    (848.0, 448.0),
    (480.0, 464.0),
    (80.0, 448.0),
    (56.0, 272.0),
    (220.0, 130.0),
    (740.0, 130.0),
    (740.0, 400.0),
    (220.0, 400.0),
];

const SHOOTER_PICKUP_SPOTS: [(f32, f32); 4] = [
    (220.0, 272.0),
    (740.0, 272.0),
    (480.0, 140.0),
    (480.0, 410.0),
];

#[derive(Debug, Clone)]
struct RunnerDirector {
    start_x: f32,
    ground_y: f32,
    ground_height: f32,
    next_chunk_x: f32,
    rng: u64,
    chunk_seq: u32,
    pool_ground: Vec<Id>,
    pool_hazard: Vec<Id>,
    pool_bar: Vec<Id>,
    pool_coin: Vec<Id>,
    ground_body: BodyConfig,
    hazard_body: BodyConfig,
    bar_body: BodyConfig,
    coin_body: BodyConfig,
    pieces: Vec<RunnerPiece>,
    bonus: u32,
    bonus_idx: Option<usize>,
    distance_idx: Option<usize>,
    score_idx: Option<usize>,
    best_idx: Option<usize>,
    coins_idx: Option<usize>,
}

fn runner_rand(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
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
    input_mask_p2: u32,
    prev_input_mask_p2: u32,
    replay_recording: bool,
    replay_log: Vec<[u32; 2]>,
    goal_reached: bool,
    changed_scene: Option<Id>,
    sound_serial: u32,
    last_sound: String,
    last_sound_kind: u32,
    last_sound_volume: f32,
    last_sound_pan: f32,
    last_sound_crossfade: f32,
    stop_serial: u32,
    last_stop: String,
    emitters: Vec<EmitterRuntime>,
    seed: u64,
    active_scene: usize,
    pending_scene: Option<usize>,
    patrol_directions: Vec<(Id, f32)>,
    damage_cooldown: u32,
    machines: Vec<MachineRuntime>,
    anim_event_log: Vec<String>,
    anim_event_serial: u32,
    last_anim_event: String,
    camera: CameraRuntime,
    paused: bool,
    rng_state: u64,
    rule_depth: u32,
    pending_triggers: VecDeque<BehaviourTrigger>,
    pending_actions: Vec<PendingAction>,
    tweens: Vec<TweenRuntime>,
    timers_fired: Vec<bool>,
    script_events: VecDeque<ScriptTriggerEvent>,
    runner: Option<RunnerDirector>,
    puzzle: Option<PuzzleRuntime>,
    shooter: Option<ShooterRuntime>,
    aim_x: f32,
    aim_y: f32,
    firing: bool,
    ai_agents: Vec<AiAgentRuntime>,
    ai_bosses: Vec<BossRuntime>,
    ai_grid_head: Vec<i32>,
    ai_grid_next: Vec<i32>,
    ai_grid_cols: usize,
    ai_grid_rows: usize,
    particles: Vec<ParticleSlot>,
    particle_cursor: usize,
    particle_count: u32,
    particle_export: Vec<f32>,
    fx_emitters: Vec<FxEmitterRuntime>,
    fx_ids: Vec<Id>,
    entity_fx: Vec<f32>,
    weather_settings: Option<WeatherSettings>,
    weather_accum: f32,
    fx_rng: u64,
    particle_quality_low: bool,
    flash_limiter: bool,
    flash_recent: Vec<(Id, u64)>,
    hit_stop_ticks: u32,
    flash_runtime: Vec<FlashRuntime>,
    opacity_tweens: Vec<OpacityTweenRuntime>,
    scale_tweens: Vec<ScaleTweenRuntime>,
    squash_runtime: Vec<SquashRuntime>,
    story_dialogue: Option<(usize, usize)>,
    story_quest_active: Vec<bool>,
    story_quest_done: Vec<bool>,
    story_inventory: Vec<u32>,
    story_equipped: Vec<bool>,
    story_prompt_npc: Option<Id>,
    story_facing: (f32, f32),
    checkpoint_serial: u32,
}

/// Serializable quest/inventory contract for the stage 28 save system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorySaveState {
    #[serde(default)]
    pub variables: Vec<VariableValue>,
    #[serde(default)]
    pub quest_active: Vec<bool>,
    #[serde(default)]
    pub quest_done: Vec<bool>,
    #[serde(default)]
    pub inventory: Vec<u32>,
    #[serde(default)]
    pub equipped: Vec<bool>,
}

pub const GAME_SAVE_VERSION: u32 = 2;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveMetadata {
    #[serde(default)]
    slot: u32,
    #[serde(default)]
    timestamp_ms: u64,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    checkpoint: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedVariable {
    index: u32,
    name: String,
    #[serde(default)]
    persistent: bool,
    value: VariableValue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedHealth {
    id: u64,
    hp: f32,
    max: f32,
}

/// Dynamic enemy-AI state for deterministic save continuation (stage 28).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedAiAgent {
    entity: u64,
    waypoint_index: usize,
    waypoint_forward: bool,
    direction: f32,
    cached_vx: f32,
    cached_vy: f32,
    next_attack_tick: u64,
    leap_until_tick: u64,
    seen: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GameSaveFile {
    save_version: u32,
    #[serde(default)]
    slot: u32,
    #[serde(default)]
    timestamp_ms: u64,
    #[serde(default)]
    scene_index: u32,
    #[serde(default)]
    scene_id: u64,
    #[serde(default)]
    scene_name: String,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    checkpoint: bool,
    #[serde(default)]
    variables: Vec<SavedVariable>,
    #[serde(default)]
    story: Option<StorySaveState>,
    #[serde(default)]
    sim: Option<SimSaveState>,
    #[serde(default)]
    health: Vec<SavedHealth>,
    #[serde(default)]
    collected: Vec<u64>,
    #[serde(default)]
    destroyed: Vec<u64>,
    #[serde(default)]
    engine_rng_state: u64,
    #[serde(default)]
    fx_rng: u64,
    #[serde(default)]
    checkpoint_serial: u32,
    #[serde(default)]
    input_mask: u32,
    #[serde(default)]
    prev_input_mask: u32,
    #[serde(default)]
    damage_cooldown: u32,
    #[serde(default)]
    story_facing_x: f32,
    #[serde(default = "default_facing_y")]
    story_facing_y: f32,
    #[serde(default)]
    ai: Vec<SavedAiAgent>,
    #[serde(default)]
    patrol_directions: Vec<(u64, f32)>,
}

fn default_facing_y() -> f32 {
    0.0
}

/// Legacy stage 27 save shape (saveVersion 1) for migration.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacySaveV1 {
    #[serde(default)]
    variables: Vec<VariableValue>,
    #[serde(default)]
    quest_active: Vec<bool>,
    #[serde(default)]
    quest_done: Vec<bool>,
    #[serde(default)]
    inventory: Vec<u32>,
    #[serde(default)]
    equipped: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistentVarsFile {
    #[serde(default)]
    variables: Vec<SavedVariable>,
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
        let quest_slots = data.quests.len();
        let item_slots = data.items.len();
        let behaviours = data.behaviours.clone();
        let timer_slots: usize = behaviours.iter().map(|item| item.rules.len()).sum();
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
            input_mask_p2: 0,
            prev_input_mask_p2: 0,
            replay_recording: false,
            replay_log: Vec::new(),
            goal_reached: false,
            changed_scene: None,
            sound_serial: 0,
            last_sound: String::new(),
            last_sound_kind: 0,
            last_sound_volume: 1.0,
            last_sound_pan: 0.0,
            last_sound_crossfade: 0.0,
            stop_serial: 0,
            last_stop: String::new(),
            emitters: Vec::new(),
            seed,
            active_scene: 0,
            pending_scene: None,
            patrol_directions: Vec::new(),
            damage_cooldown: 0,
            machines: Vec::new(),
            anim_event_log: Vec::new(),
            anim_event_serial: 0,
            last_anim_event: String::new(),
            camera: CameraRuntime::default(),
            paused: false,
            rng_state: seed ^ 0x9e37_79b9_7f4a_7c15,
            rule_depth: 0,
            pending_triggers: VecDeque::new(),
            pending_actions: Vec::new(),
            tweens: Vec::new(),
            timers_fired: vec![false; timer_slots],
            script_events: VecDeque::new(),
            runner: None,
            puzzle: None,
            shooter: None,
            aim_x: 1.0,
            aim_y: 0.0,
            firing: false,
            ai_agents: Vec::new(),
            ai_bosses: Vec::new(),
            ai_grid_head: Vec::new(),
            ai_grid_next: Vec::new(),
            ai_grid_cols: 1,
            ai_grid_rows: 1,
            particles: vec![ParticleSlot::default(); MAX_PARTICLES],
            particle_cursor: 0,
            particle_count: 0,
            particle_export: vec![0.0; MAX_PARTICLES * PARTICLE_STRIDE],
            fx_emitters: Vec::new(),
            fx_ids: Vec::new(),
            entity_fx: Vec::new(),
            weather_settings: None,
            weather_accum: 0.0,
            fx_rng: seed ^ 0x5041_5254_4943_4c45,
            particle_quality_low: false,
            flash_limiter: false,
            flash_recent: Vec::new(),
            hit_stop_ticks: 0,
            flash_runtime: Vec::new(),
            opacity_tweens: Vec::new(),
            scale_tweens: Vec::new(),
            squash_runtime: Vec::new(),
            story_dialogue: None,
            story_quest_active: vec![false; quest_slots],
            story_quest_done: vec![false; quest_slots],
            story_inventory: vec![0; item_slots],
            story_equipped: vec![false; item_slots],
            story_prompt_npc: None,
            story_facing: (1.0, 0.0),
            checkpoint_serial: 0,
        };
        engine.setup_runner();
        engine.setup_puzzle();
        engine.setup_shooter();
        engine.setup_ai();
        engine.setup_fx();
        engine.reset_camera();
        engine.reset_emitters();
        engine.machines = engine.build_machines();
        engine.run_rules(&BehaviourTrigger::OnStart, None, None, None);
        engine.flush_pending_deaths();
        // OnStart scene changes are recorded but do not replace the initial
        // world until a gameplay trigger changes scenes.
        engine.pending_scene = None;
        engine.update_quests();
        engine.update_interaction_prompt();
        engine
    }

    fn setup_runner(&mut self) {
        self.runner = None;
        let Some(scene) = self.data.scenes.get(self.active_scene).cloned() else {
            return;
        };
        if !scene.runner || self.data.runner_chunks.is_empty() {
            return;
        }
        let tagged = |tag: &str| -> Vec<Id> {
            scene
                .entities
                .iter()
                .filter(|entity| {
                    entity.components.iter().any(|component| {
                        matches!(component, Component::Tag(t) if t.tags.iter().any(|t| t == tag))
                    })
                })
                .map(|entity| entity.id)
                .collect()
        };
        let body_of = |id: Id| -> Option<BodyConfig> {
            scene
                .entities
                .iter()
                .find(|entity| entity.id == id)
                .and_then(|entity| {
                    entity
                        .components
                        .iter()
                        .find_map(|component| match component {
                            Component::Body(body) => Some(BodyConfig {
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
                            }),
                            _ => None,
                        })
                })
        };
        let config = scene.entities.iter().find_map(|entity| {
            entity.components.iter().find_map(|component| {
                if let Component::RunnerMotor(motor) = component {
                    Some(RunnerConfig {
                        base_speed: motor.base_speed,
                        max_speed: motor.max_speed,
                        speed_ramp: motor.speed_ramp,
                        jump_power: motor.jump_power,
                        gravity: motor.gravity,
                        slide_seconds: motor.slide_seconds,
                    })
                } else {
                    None
                }
            })
        });
        let Some(_config) = config else {
            return;
        };
        let pool_ground = tagged("runnerGround");
        let pool_hazard = tagged("runnerHazard");
        let pool_bar = tagged("runnerBar");
        let pool_coin = tagged("runnerCoin");
        let (Some(ground_body), Some(hazard_body), Some(bar_body), Some(coin_body)) = (
            pool_ground.first().copied().and_then(body_of),
            pool_hazard.first().copied().and_then(body_of),
            pool_bar.first().copied().and_then(body_of),
            pool_coin.first().copied().and_then(body_of),
        ) else {
            return;
        };
        for id in pool_ground
            .iter()
            .chain(pool_hazard.iter())
            .chain(pool_bar.iter())
            .chain(pool_coin.iter())
        {
            self.sim.hide_entity(*id);
        }
        let var_idx = |name: &str| {
            self.data
                .variables
                .iter()
                .position(|variable| variable.name == name)
        };
        let seed_idx = var_idx("seed");
        let bonus_idx = var_idx("bonus");
        let distance_idx = var_idx("distance");
        let score_idx = var_idx("score");
        let best_idx = var_idx("best");
        let coins_idx = var_idx("coins");
        let ground_height = 96.0_f32;
        let ground_y = scene.height - ground_height;
        let mut dir = RunnerDirector {
            start_x: 96.0,
            ground_y,
            ground_height,
            next_chunk_x: 640.0,
            rng: self.seed ^ 0x5255_4e4e_4552_0001,
            chunk_seq: 0,
            pool_ground,
            pool_hazard,
            pool_bar,
            pool_coin,
            ground_body,
            hazard_body,
            bar_body,
            coin_body,
            pieces: Vec::with_capacity(64),
            bonus: 0,
            bonus_idx,
            distance_idx,
            score_idx,
            best_idx,
            coins_idx,
        };
        for index in [bonus_idx, distance_idx, score_idx, coins_idx]
            .into_iter()
            .flatten()
        {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                *slot = 0.0;
            }
        }
        if let Some(index) = seed_idx {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                *slot = (self.seed % 16_777_216) as f32;
            }
        }
        if let Some(index) = best_idx {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                *slot = slot.max(0.0);
            }
        }
        self.spawn_runner_ground(&mut dir, 0.0, 640.0);
        self.runner = Some(dir);
    }

    fn runner_alloc(pool: &[Id], pieces: &[RunnerPiece]) -> Option<Id> {
        pool.iter()
            .copied()
            .find(|id| !pieces.iter().any(|piece| piece.entity == *id))
    }

    fn spawn_runner_ground(&mut self, dir: &mut RunnerDirector, x: f32, w: f32) -> Option<Id> {
        let id = Self::runner_alloc(&dir.pool_ground, &dir.pieces)?;
        let mut body = dir.ground_body;
        body.kind = SimBodyKind::Static;
        body.trigger = false;
        body.offset_x = 0.0;
        body.offset_y = 0.0;
        body.width = w;
        body.height = dir.ground_height;
        self.sim
            .respawn_entity(id, x, dir.ground_y, Some(body), None);
        self.sim
            .set_entity_scale(id, w / 32.0, dir.ground_height / 32.0);
        dir.pieces.push(RunnerPiece {
            entity: id,
            kind: 0,
            x,
            y: dir.ground_y,
            w,
            h: dir.ground_height,
            scored: true,
        });
        Some(id)
    }

    fn spawn_runner_hazard(&mut self, dir: &mut RunnerDirector, x: f32, h: f32) -> Option<Id> {
        let id = Self::runner_alloc(&dir.pool_hazard, &dir.pieces)?;
        let mut body = dir.hazard_body;
        body.kind = SimBodyKind::Static;
        body.trigger = true;
        body.offset_x = 0.0;
        body.offset_y = 0.0;
        body.width = 32.0;
        body.height = h;
        let y = dir.ground_y - h;
        self.sim.respawn_entity(id, x, y, Some(body), None);
        self.sim.set_entity_scale(id, 1.0, h / 32.0);
        dir.pieces.push(RunnerPiece {
            entity: id,
            kind: 1,
            x,
            y,
            w: 32.0,
            h,
            scored: false,
        });
        Some(id)
    }

    fn spawn_runner_bar(&mut self, dir: &mut RunnerDirector, x: f32, clearance: u32) -> Option<Id> {
        let id = Self::runner_alloc(&dir.pool_bar, &dir.pieces)?;
        let mut body = dir.bar_body;
        body.kind = SimBodyKind::Static;
        body.trigger = true;
        body.offset_x = 0.0;
        body.offset_y = 0.0;
        body.width = 48.0;
        body.height = 32.0;
        let y = dir.ground_y - clearance as f32 * 32.0 - 32.0;
        self.sim.respawn_entity(id, x, y, Some(body), None);
        self.sim.set_entity_scale(id, 1.5, 1.0);
        dir.pieces.push(RunnerPiece {
            entity: id,
            kind: 2,
            x,
            y,
            w: 48.0,
            h: 32.0,
            scored: false,
        });
        Some(id)
    }

    fn spawn_runner_coin(&mut self, dir: &mut RunnerDirector, x: f32, y: f32) -> Option<Id> {
        let id = Self::runner_alloc(&dir.pool_coin, &dir.pieces)?;
        let mut body = dir.coin_body;
        body.kind = SimBodyKind::Static;
        body.trigger = true;
        body.offset_x = 0.0;
        body.offset_y = 0.0;
        self.collected.retain(|item| *item != id);
        self.destroyed.retain(|item| *item != id);
        self.sim.respawn_entity(id, x, y, Some(body), None);
        self.sim.set_entity_scale(id, 1.25, 1.25);
        dir.pieces.push(RunnerPiece {
            entity: id,
            kind: 3,
            x,
            y,
            w: body.width,
            h: body.height,
            scored: true,
        });
        Some(id)
    }

    fn place_runner_chunk(&mut self, dir: &mut RunnerDirector, chunk: &pixia_ir::RunnerChunk) {
        let tile = pixia_ir::RUNNER_TILE;
        let chunk_x = dir.next_chunk_x;
        let width = chunk.width_tiles as f32 * tile;
        let gap_w = chunk.gap_tiles as f32 * tile;
        if gap_w <= 0.0 {
            self.spawn_runner_ground(dir, chunk_x, width);
        } else {
            let before = chunk.gap_start as f32 * tile;
            if before > 0.0 {
                self.spawn_runner_ground(dir, chunk_x, before);
            }
            let after = width - before - gap_w;
            if after > 0.0 {
                self.spawn_runner_ground(dir, chunk_x + before + gap_w, after);
            }
        }
        if chunk.obstacle_height > 0 && chunk.obstacle_tile > 0 {
            self.spawn_runner_hazard(
                dir,
                chunk_x + chunk.obstacle_tile as f32 * tile,
                chunk.obstacle_height as f32 * tile,
            );
        }
        if chunk.slide_tile > 0 && chunk.slide_clearance > 0 {
            self.spawn_runner_bar(
                dir,
                chunk_x + chunk.slide_tile as f32 * tile,
                chunk.slide_clearance,
            );
        }
        for index in 0..chunk.coins {
            let tile_pos = (chunk.gap_start + chunk.gap_tiles + 1 + index * 2)
                .min(chunk.width_tiles.saturating_sub(2));
            let x = chunk_x + tile_pos as f32 * tile;
            let y = dir.ground_y - 44.0 - (index % 2) as f32 * 32.0 - (index / 2) as f32 * 16.0;
            self.spawn_runner_coin(dir, x, y);
        }
        dir.next_chunk_x += width;
        dir.chunk_seq += 1;
    }

    fn set_number_variable(&mut self, index: Option<usize>, value: f32) {
        if let Some(index) = index {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                *slot = value;
            }
        }
    }

    fn add_named_variable(&mut self, name: &str, delta: f32) {
        let Some(index) = self
            .data
            .variables
            .iter()
            .position(|variable| variable.name == name)
        else {
            return;
        };
        if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
            *slot += delta;
        }
    }

    fn update_runner(&mut self) {
        let Some(mut dir) = self.runner.take() else {
            return;
        };
        let Some(player) = self.player_id else {
            self.runner = Some(dir);
            return;
        };
        let alive = self
            .health
            .iter()
            .find(|(id, _, _)| *id == player)
            .map(|(_, hp, _)| *hp > 0.0)
            .unwrap_or(true);
        let Some((px, py, _pw, ph)) = self.sim.effective_bounds(player) else {
            self.runner = Some(dir);
            return;
        };
        if !alive {
            self.runner = Some(dir);
            return;
        }
        let mut spawned = 0;
        while dir.next_chunk_x < px + 1600.0 && dir.chunk_seq < 20000 && spawned < 8 {
            let difficulty = ((px - dir.start_x).max(0.0) / 2600.0).clamp(0.0, 1.0);
            let candidates: Vec<pixia_ir::RunnerChunk> = self
                .data
                .runner_chunks
                .iter()
                .filter(|chunk| (chunk.difficulty - difficulty).abs() <= 0.34)
                .cloned()
                .collect();
            let pool = if candidates.is_empty() {
                &self.data.runner_chunks
            } else {
                &candidates
            };
            if pool.is_empty() {
                break;
            }
            let pick = (runner_rand(&mut dir.rng) % pool.len() as u64) as usize;
            let chunk = pool[pick].clone();
            self.place_runner_chunk(&mut dir, &chunk);
            spawned += 1;
        }
        let cutoff = px - 520.0;
        let mut kept = Vec::with_capacity(dir.pieces.len());
        for piece in dir.pieces.drain(..) {
            if piece.x + piece.w < cutoff {
                self.sim.hide_entity(piece.entity);
            } else {
                kept.push(piece);
            }
        }
        dir.pieces = kept;
        let player_bottom = py + ph;
        for piece in &mut dir.pieces {
            if piece.scored || piece.x + piece.w > px {
                continue;
            }
            piece.scored = true;
            match piece.kind {
                1 => {
                    let clearance = piece.y - player_bottom;
                    if (0.0..=18.0).contains(&clearance) {
                        dir.bonus += 25;
                    }
                }
                2 => {
                    let clearance = py - (piece.y + piece.h);
                    if (0.0..=12.0).contains(&clearance) {
                        dir.bonus += 25;
                    }
                }
                _ => {}
            }
        }
        let distance = ((px - dir.start_x).max(0.0) / pixia_ir::RUNNER_TILE).floor();
        let coins = dir
            .coins_idx
            .and_then(|index| match self.variables.get(index) {
                Some(VariableValue::Number(value)) => Some(*value),
                _ => None,
            })
            .unwrap_or(0.0);
        let score = distance + coins * 10.0 + dir.bonus as f32;
        self.set_number_variable(dir.distance_idx, distance);
        self.set_number_variable(dir.score_idx, score);
        self.set_number_variable(dir.bonus_idx, dir.bonus as f32);
        let best = dir
            .best_idx
            .and_then(|index| match self.variables.get(index) {
                Some(VariableValue::Number(value)) => Some(*value),
                _ => None,
            })
            .unwrap_or(0.0)
            .max(score);
        self.set_number_variable(dir.best_idx, best);
        if py + ph > dir.ground_y + 40.0 {
            let mut died = false;
            if let Some((_, hp, _)) = self.health.iter_mut().find(|(id, _, _)| *id == player) {
                if *hp > 0.0 {
                    *hp = 0.0;
                    died = true;
                }
            }
            if died && !self.pending_deaths.contains(&player) {
                self.pending_deaths.push(player);
            }
        }
        self.runner = Some(dir);
    }

    fn sync_puzzle_visuals(&mut self, pr: &PuzzleRuntime) {
        let def = pr.game.def();
        let (px, py) = pr.game.state.player;
        self.sim.set_entity_position(
            pr.player_entity,
            px as f32 * PUZZLE_CELL,
            py as f32 * PUZZLE_CELL,
        );
        for (index, entity) in pr.block_entities.iter().enumerate() {
            if let Some((bx, by)) = pr.game.state.blocks.get(index) {
                self.sim.set_entity_position(
                    *entity,
                    *bx as f32 * PUZZLE_CELL,
                    *by as f32 * PUZZLE_CELL,
                );
            }
        }
        let open = pr.game.doors_open();
        for (cell, entity) in &pr.door_entities {
            let x = (*cell % def.width) as f32 * PUZZLE_CELL;
            let y = (*cell / def.width) as f32 * PUZZLE_CELL;
            if open {
                self.sim.hide_entity(*entity);
            } else {
                self.sim.set_entity_position(*entity, x, y);
            }
        }
    }

    fn setup_puzzle(&mut self) {
        self.puzzle = None;
        let Some(scene) = self.data.scenes.get(self.active_scene).cloned() else {
            return;
        };
        let Some(def) = extract_puzzle_def(&scene) else {
            return;
        };
        let mut player_entity = None;
        let mut block_entities = Vec::new();
        let mut door_entities = Vec::new();
        let mut par_moves = 20_u32;
        for entity in &scene.entities {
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
            if let Some(Component::GridMotor(motor)) = entity
                .components
                .iter()
                .find(|component| matches!(component, Component::GridMotor(_)))
            {
                if player_entity.is_none() {
                    player_entity = Some(entity.id);
                    par_moves = if motor.par_moves == 0 {
                        20
                    } else {
                        motor.par_moves
                    };
                }
            }
            let cell = entity.components.iter().find_map(|component| {
                if let Component::Transform(transform) = component {
                    let cx = (transform.x / PUZZLE_CELL).floor() as i32;
                    let cy = (transform.y / PUZZLE_CELL).floor() as i32;
                    def.idx(cx, cy)
                } else {
                    None
                }
            });
            if tags.iter().any(|tag| tag == "puzzleBlock") {
                block_entities.push(entity.id);
            }
            if tags.iter().any(|tag| tag == "puzzleDoor") {
                if let Some(cell) = cell {
                    door_entities.push((cell, entity.id));
                }
            }
        }
        let Some(player_entity) = player_entity else {
            return;
        };
        let game = PuzzleGame::new(def);
        let block_on_target = (0..game.state.blocks.len())
            .map(|index| game.block_on_target(index))
            .collect();
        let var_idx = |name: &str| {
            self.data
                .variables
                .iter()
                .position(|variable| variable.name == name)
        };
        let moves_idx = var_idx("moves");
        let stars_idx = var_idx("stars");
        let star_vars = (1..=10)
            .map(|level| var_idx(&format!("s{level}")))
            .collect::<Vec<_>>();
        for index in [moves_idx, stars_idx].into_iter().flatten() {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                *slot = 0.0;
            }
        }
        let pr = PuzzleRuntime {
            game,
            player_entity,
            block_entities,
            door_entities,
            par_moves,
            win_delay: 0,
            level_index: self.active_scene,
            moves_idx,
            stars_idx,
            star_vars,
            block_on_target,
        };
        self.sync_puzzle_visuals(&pr);
        self.puzzle = Some(pr);
    }

    fn shooter_sound(&mut self, clip: &str, volume: f32) {
        self.sound_serial = self.sound_serial.wrapping_add(1);
        self.last_sound = clip.to_string();
        self.last_sound_kind = 0;
        self.last_sound_volume = volume.clamp(0.0, 1.0);
        self.last_sound_pan = 0.0;
        self.last_sound_crossfade = 0.0;
    }

    /// Sets the aim direction (unit vector) for the arena shooter (stage 23).
    pub fn set_aim(&mut self, dx: f32, dy: f32) -> u32 {
        if !dx.is_finite() || !dy.is_finite() {
            return 0;
        }
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            return 0;
        }
        self.aim_x = dx / len;
        self.aim_y = dy / len;
        1
    }

    /// Aims from the player toward a world-space point (mouse/touch).
    pub fn aim_at(&mut self, world_x: f32, world_y: f32) -> u32 {
        let Some(player) = self.player_id else {
            return 0;
        };
        let Some((px, py, pw, ph)) = self.sim.entity_bounds(player) else {
            return 0;
        };
        self.set_aim(world_x - (px + pw * 0.5), world_y - (py + ph * 0.5))
    }

    /// Holds/releases the fire trigger (mouse/touch/gamepad).
    pub fn set_fire(&mut self, active: u32) -> u32 {
        self.firing = active != 0;
        1
    }

    pub fn shooter_wave(&self) -> usize {
        self.shooter.as_ref().map_or(0, |sr| sr.wave_index)
    }

    pub fn shooter_boss_phase(&self) -> u8 {
        self.shooter
            .as_ref()
            .and_then(|sr| sr.boss.as_ref())
            .filter(|boss| boss.active)
            .map_or(0, |boss| boss.phase)
    }

    pub fn shooter_bullet_count(&self) -> usize {
        self.shooter
            .as_ref()
            .map_or(0, |sr| sr.bullets.active_count())
    }

    pub fn shooter_weapon_level(&self) -> u32 {
        self.shooter.as_ref().map_or(0, |sr| sr.weapon_level)
    }

    pub fn shooter_hit_stop(&self) -> u32 {
        self.shooter.as_ref().map_or(0, |sr| sr.hit_stop)
    }

    /// Snapshot of active pooled bullets (x, y, vx, vy, team) for tests/bots.
    pub fn shooter_bullets_snapshot(&self) -> Vec<(f32, f32, f32, f32, u8)> {
        self.shooter.as_ref().map_or_else(Vec::new, |sr| {
            sr.bullets
                .bullets()
                .iter()
                .filter(|bullet| bullet.active)
                .map(|bullet| (bullet.x, bullet.y, bullet.vx, bullet.vy, bullet.team as u8))
                .collect()
        })
    }

    fn setup_shooter(&mut self) {
        self.shooter = None;
        if self.data.shooter_waves.is_empty() {
            return;
        }
        let Some(scene) = self.data.scenes.get(self.active_scene).cloned() else {
            return;
        };
        let tagged = |tag: &str| -> Vec<Id> {
            scene
                .entities
                .iter()
                .filter(|entity| {
                    entity.components.iter().any(|component| {
                        matches!(component, Component::Tag(t) if t.tags.iter().any(|name| name == tag))
                    })
                })
                .map(|entity| entity.id)
                .collect()
        };
        let Some(player) = tagged("shooterPlayer").into_iter().next() else {
            return;
        };
        let enemies: Vec<ShooterEnemy> = tagged("shooterEnemy")
            .into_iter()
            .map(|entity| ShooterEnemy {
                entity,
                active: false,
                hp: 0.0,
                speed: 0.0,
                fire_ticks: 1,
                fire_cd: 0,
                flash: 0,
            })
            .collect();
        let mut pickups = Vec::new();
        for entity in tagged("shooterPickupHealth") {
            pickups.push(ShooterPickup {
                entity,
                kind: 0,
                active: false,
            });
        }
        for entity in tagged("shooterPickupWeapon") {
            pickups.push(ShooterPickup {
                entity,
                kind: 1,
                active: false,
            });
        }
        let bullet_visuals = tagged("shooterBulletVisual");
        let boss = tagged("shooterBoss").into_iter().next().map(|entity| {
            let hp = self.data.shooter_boss.as_ref().map_or(1.0, |boss| boss.hp);
            ShooterBossRuntime {
                entity,
                active: false,
                hp,
                max_hp: hp.max(1.0),
                phase: 0,
                fire_cd: 0,
                pattern: 0,
                flash: 0,
            }
        });
        let hidden: Vec<Id> = enemies
            .iter()
            .map(|enemy| enemy.entity)
            .chain(pickups.iter().map(|pickup| pickup.entity))
            .chain(bullet_visuals.iter().copied())
            .chain(boss.iter().map(|boss| boss.entity))
            .collect();
        for id in hidden {
            self.sim.hide_entity(id);
        }
        let cap = bullet_visuals
            .len()
            .clamp(1, pixia_physics::MAX_SHOOTER_BULLETS);
        let target_cap = enemies.len() + 2;
        let wave_idx = self
            .data
            .variables
            .iter()
            .position(|variable| variable.name == "wave");
        let score_idx = self
            .data
            .variables
            .iter()
            .position(|variable| variable.name == "score");
        let boss_phase_idx = self
            .data
            .variables
            .iter()
            .position(|variable| variable.name == "boss_phase");
        let weapon_idx = self
            .data
            .variables
            .iter()
            .position(|variable| variable.name == "weapon");
        for index in [wave_idx, score_idx, boss_phase_idx, weapon_idx]
            .into_iter()
            .flatten()
        {
            self.set_number_variable(Some(index), 0.0);
        }
        let sr = ShooterRuntime {
            player,
            arena_w: scene.width,
            arena_h: scene.height,
            enemies,
            boss,
            pickups,
            bullet_visuals,
            bullets: BulletPool::new(cap),
            targets: Vec::with_capacity(target_cap),
            pending_hits: Vec::with_capacity(cap),
            wave_index: 0,
            spawned_in_wave: 0,
            spawn_cd: 0,
            intermission: 75,
            phase: 0,
            player_fire_cd: 0,
            player_invuln: 0,
            player_knock_x: 0.0,
            player_knock_y: 0.0,
            weapon_level: 0,
            weapon_ticks: 0,
            hit_stop: 0,
            victory_delay: 0,
            boss_age: 0,
            score: 0.0,
            score_idx,
            wave_idx,
            boss_phase_idx,
            weapon_idx,
        };
        self.shooter = Some(sr);
    }

    fn shooter_damage_player(
        &mut self,
        sr: &mut ShooterRuntime,
        amount: f32,
        from_x: f32,
        from_y: f32,
    ) {
        if sr.player_invuln > 0 || amount <= 0.0 {
            return;
        }
        let died =
            if let Some((_, hp, _)) = self.health.iter_mut().find(|(id, _, _)| *id == sr.player) {
                if *hp <= 0.0 {
                    return;
                }
                *hp = (*hp - amount).max(0.0);
                *hp <= 0.0
            } else {
                return;
            };
        sr.player_invuln = 45;
        if let Some((px, py, pw, ph)) = self.sim.entity_bounds(sr.player) {
            let cx = px + pw * 0.5;
            let cy = py + ph * 0.5;
            let dx = cx - from_x;
            let dy = cy - from_y;
            let len = (dx * dx + dy * dy).sqrt();
            if len > 1e-4 {
                sr.player_knock_x = dx / len * 240.0;
                sr.player_knock_y = dy / len * 240.0;
            }
        }
        sr.hit_stop = sr.hit_stop.max(4);
        self.camera.trauma = (self.camera.trauma + 0.45).min(1.0);
        self.shooter_sound("hurt", 0.8);
        if died && !self.pending_deaths.contains(&sr.player) {
            self.pending_deaths.push(sr.player);
        }
    }

    fn update_shooter(&mut self) {
        let Some(mut sr) = self.shooter.take() else {
            return;
        };
        let player = sr.player;
        let alive = self
            .health
            .iter()
            .find(|(id, _, _)| *id == player)
            .map(|(_, hp, _)| *hp > 0.0)
            .unwrap_or(true);
        if !alive && sr.phase != 4 {
            // Game over: freeze the arena and keep the death state visible.
            for (index, visual) in sr.bullet_visuals.iter().enumerate() {
                let active = sr
                    .bullets
                    .bullets()
                    .get(index)
                    .map(|bullet| bullet.active)
                    .unwrap_or(false);
                if !active {
                    self.sim.hide_entity(*visual);
                }
            }
            self.set_number_variable(sr.score_idx, sr.score);
            self.shooter = Some(sr);
            return;
        }

        let wave_count = self.data.shooter_waves.len();
        // Phase transitions.
        if sr.phase == 4 {
            if sr.victory_delay > 0 {
                sr.victory_delay -= 1;
                if sr.victory_delay == 0 {
                    self.goal_reached = true;
                }
            }
        } else if sr.phase == 0 || sr.phase == 2 {
            if sr.intermission > 0 {
                sr.intermission -= 1;
            } else if sr.phase == 0 {
                if sr.wave_index < wave_count {
                    let pickups = self.data.shooter_waves[sr.wave_index].pickups;
                    sr.spawned_in_wave = 0;
                    sr.spawn_cd = 0;
                    sr.phase = 1;
                    let wave_no = sr.wave_index as f32 + 1.0;
                    self.set_number_variable(sr.wave_idx, wave_no);
                    for pickup_index in 0..pickups as usize {
                        let kind = ((sr.wave_index + pickup_index) % 2) as u8;
                        if let Some(slot) = sr
                            .pickups
                            .iter()
                            .position(|pickup| !pickup.active && pickup.kind == kind)
                        {
                            let spot = SHOOTER_PICKUP_SPOTS[(sr.wave_index + pickup_index) % 4];
                            sr.pickups[slot].active = true;
                            let entity = sr.pickups[slot].entity;
                            self.sim
                                .set_entity_position(entity, spot.0 - 14.0, spot.1 - 14.0);
                        }
                    }
                } else if self.data.shooter_boss.is_some() {
                    sr.phase = 2;
                    sr.intermission = 70;
                } else {
                    sr.phase = 4;
                    sr.victory_delay = 24;
                }
            } else {
                // Activate the boss after the intro intermission.
                if let Some(boss_cfg) = self.data.shooter_boss.clone() {
                    if let Some(boss) = sr.boss.as_mut() {
                        boss.active = true;
                        boss.hp = boss_cfg.hp;
                        boss.max_hp = boss_cfg.hp.max(1.0);
                        boss.phase = 1;
                        boss.fire_cd = boss_cfg.fire_interval;
                        boss.pattern = 0;
                        boss.flash = 0;
                        let entity = boss.entity;
                        self.sim
                            .set_entity_position(entity, sr.arena_w * 0.5 - 35.0, 92.0);
                        sr.boss_age = 0;
                        sr.phase = 3;
                        self.set_number_variable(sr.boss_phase_idx, 1.0);
                        self.camera.trauma = (self.camera.trauma + 0.5).min(1.0);
                        self.shooter_sound("jump", 0.8);
                    } else {
                        sr.phase = 4;
                        sr.victory_delay = 24;
                    }
                } else {
                    sr.phase = 4;
                    sr.victory_delay = 24;
                }
            }
        } else if sr.phase == 1 {
            let wave_enemies = self.data.shooter_waves[sr.wave_index].enemies;
            let interval = self.data.shooter_waves[sr.wave_index].interval_ticks;
            if sr.spawned_in_wave < wave_enemies {
                if sr.spawn_cd == 0 {
                    if let Some(slot) = sr.enemies.iter().position(|enemy| !enemy.active) {
                        let spawn =
                            SHOOTER_SPAWNS[(sr.spawned_in_wave as usize + sr.wave_index * 3) % 12];
                        let wave = &self.data.shooter_waves[sr.wave_index];
                        let hp = wave.enemy_hp;
                        let speed = wave.enemy_speed;
                        let fire_ticks = wave.enemy_fire_ticks;
                        let enemy = &mut sr.enemies[slot];
                        enemy.active = true;
                        enemy.hp = hp;
                        enemy.speed = speed;
                        enemy.fire_ticks = fire_ticks;
                        enemy.fire_cd = 45 + (sr.spawned_in_wave % 5) * 12;
                        enemy.flash = 0;
                        let entity = enemy.entity;
                        self.sim
                            .set_entity_position(entity, spawn.0 - 16.0, spawn.1 - 16.0);
                        self.sim.set_entity_scale(entity, 1.2, 1.2);
                        sr.spawned_in_wave += 1;
                        sr.spawn_cd = interval.max(1);
                    } else {
                        sr.spawn_cd = 5;
                    }
                } else {
                    sr.spawn_cd -= 1;
                }
            }
            let active_enemies = sr.enemies.iter().filter(|enemy| enemy.active).count();
            if sr.spawned_in_wave >= wave_enemies && active_enemies == 0 {
                sr.wave_index += 1;
                if sr.wave_index < wave_count {
                    sr.phase = 0;
                    sr.intermission = 70;
                } else if self.data.shooter_boss.is_some() {
                    sr.phase = 2;
                    sr.intermission = 70;
                } else {
                    sr.phase = 4;
                    sr.victory_delay = 24;
                }
            }
        }

        // Cooldowns / timers.
        if sr.player_fire_cd > 0 {
            sr.player_fire_cd -= 1;
        }
        if sr.player_invuln > 0 {
            sr.player_invuln -= 1;
        }
        if sr.weapon_ticks > 0 {
            sr.weapon_ticks -= 1;
            if sr.weapon_ticks == 0 {
                sr.weapon_level = 0;
            }
        }
        let weapon_var = if sr.weapon_level > 0 { 1.0 } else { 0.0 };
        self.set_number_variable(sr.weapon_idx, weapon_var);

        // Player knockback (tuned deceleration; decays rapidly).
        if sr.player_knock_x.abs() + sr.player_knock_y.abs() > 1.0 {
            if let Some((px, py, pw, ph)) = self.sim.entity_bounds(player) {
                let nx = (px + sr.player_knock_x * FIXED_DT)
                    .clamp(36.0, (sr.arena_w - 36.0 - pw).max(36.0));
                let ny = (py + sr.player_knock_y * FIXED_DT)
                    .clamp(36.0, (sr.arena_h - 36.0 - ph).max(36.0));
                self.sim.set_entity_position(player, nx, ny);
            }
            sr.player_knock_x *= 0.82;
            sr.player_knock_y *= 0.82;
        }

        // Player firing along the aim vector (mouse/touch/gamepad).
        if self.firing && sr.player_fire_cd == 0 && sr.phase != 4 {
            if let Some((px, py, pw, ph)) = self.sim.entity_bounds(player) {
                let cx = px + pw * 0.5;
                let cy = py + ph * 0.5;
                let ax = self.aim_x;
                let ay = self.aim_y;
                let shots = if sr.weapon_level > 0 { 3 } else { 1 };
                for shot in 0..shots {
                    let offset = if shots == 3 {
                        (shot as f32 - 1.0) * 0.17
                    } else {
                        0.0
                    };
                    let (s_off, c_off) = offset.sin_cos();
                    let rx = ax * c_off - ay * s_off;
                    let ry = ax * s_off + ay * c_off;
                    let _ = sr.bullets.spawn(
                        player,
                        Team::Player,
                        cx + rx * 18.0,
                        cy + ry * 18.0,
                        rx * 520.0,
                        ry * 520.0,
                        1.0,
                        80,
                        3.0,
                    );
                }
                sr.player_fire_cd = 11;
            }
        }

        let player_center = self
            .sim
            .entity_bounds(player)
            .map(|(px, py, pw, ph)| (px + pw * 0.5, py + ph * 0.5))
            .unwrap_or((sr.arena_w * 0.5, sr.arena_h * 0.5));

        // Pickups (health / weapon orbs).
        for index in 0..sr.pickups.len() {
            if !sr.pickups[index].active {
                continue;
            }
            let entity = sr.pickups[index].entity;
            let kind = sr.pickups[index].kind;
            let Some((px, py, _, _)) = self.sim.entity_bounds(entity) else {
                continue;
            };
            let dx = px + 14.0 - player_center.0;
            let dy = py + 14.0 - player_center.1;
            if dx * dx + dy * dy <= 30.0 * 30.0 {
                sr.pickups[index].active = false;
                self.sim.hide_entity(entity);
                if kind == 0 {
                    if let Some((_, hp, max)) =
                        self.health.iter_mut().find(|(id, _, _)| *id == player)
                    {
                        *hp = (*hp + 1.0).min(*max);
                    }
                } else {
                    sr.weapon_level = 1;
                    sr.weapon_ticks = 360;
                }
                self.shooter_sound("coin", 0.8);
            }
        }

        // Active enemies: chase, contact damage, fire toward player.
        for index in 0..sr.enemies.len() {
            if !sr.enemies[index].active {
                continue;
            }
            let entity = sr.enemies[index].entity;
            let Some((ex, ey, _, _)) = self.sim.entity_bounds(entity) else {
                continue;
            };
            let cx = ex + 16.0;
            let cy = ey + 16.0;
            let dx = player_center.0 - cx;
            let dy = player_center.1 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let speed = sr.enemies[index].speed;
            if dist > 44.0 {
                let step = speed * FIXED_DT;
                let nx = (ex + dx / dist * step).clamp(36.0, sr.arena_w - 68.0);
                let ny = (ey + dy / dist * step).clamp(36.0, sr.arena_h - 68.0);
                self.sim.set_entity_position(entity, nx, ny);
            } else if sr.player_invuln == 0 {
                self.shooter_damage_player(&mut sr, 1.0, cx, cy);
            }
            if sr.enemies[index].fire_cd > 0 {
                sr.enemies[index].fire_cd -= 1;
            } else if dist > 1.0 {
                sr.enemies[index].fire_cd = sr.enemies[index].fire_ticks.max(1);
                let vx = dx / dist * 175.0;
                let vy = dy / dist * 175.0;
                let _ = sr
                    .bullets
                    .spawn(entity, Team::Enemy, cx, cy, vx, vy, 1.0, 150, 3.0);
            }
            if sr.enemies[index].flash > 0 {
                sr.enemies[index].flash -= 1;
                let scale = if sr.enemies[index].flash % 2 == 0 {
                    1.35
                } else {
                    1.2
                };
                self.sim.set_entity_scale(entity, scale, scale);
            }
        }

        // Boss movement + phase pattern shooting.
        if sr.phase == 3 {
            if let Some(boss_cfg) = self.data.shooter_boss.clone() {
                sr.boss_age = sr.boss_age.wrapping_add(1);
                let age = sr.boss_age as f32;
                let bx = sr.arena_w * 0.5 + (age * 0.015).sin() * sr.arena_w * 0.28;
                let by = 116.0 + (age * 0.034).sin() * 22.0;
                let mut boss_entity = Id(0);
                if let Some(boss) = sr.boss.as_mut() {
                    if boss.active {
                        boss_entity = boss.entity;
                    }
                }
                if boss_entity.raw() != 0 {
                    self.sim
                        .set_entity_position(boss_entity, bx - 35.0, by - 35.0);
                    let (b_phase, b_fire_interval, _b_hp) = match sr.boss.as_ref() {
                        Some(boss) if boss.active => (boss.phase, boss_cfg.fire_interval, boss.hp),
                        _ => (0, 1, 0.0),
                    };
                    if b_phase > 0 {
                        let mut fire = false;
                        if let Some(boss) = sr.boss.as_mut() {
                            if boss.fire_cd > 0 {
                                boss.fire_cd -= 1;
                            } else {
                                boss.fire_cd = b_fire_interval.max(1);
                                boss.pattern = boss.pattern.wrapping_add(1);
                                fire = true;
                            }
                        }
                        if fire {
                            let pattern = sr.boss.as_ref().map_or(0, |boss| boss.pattern);
                            let speed = boss_cfg.bullet_speed;
                            let aimed = (player_center.0 - bx, player_center.1 - by);
                            let aim_angle = aimed.1.atan2(aimed.0);
                            if b_phase == 1 {
                                let shots = 3;
                                let spread = 0.16_f32;
                                for shot in 0..shots {
                                    let angle: f32 = aim_angle
                                        + (shot as f32 - (shots - 1) as f32 * 0.5) * spread;
                                    let _ = sr.bullets.spawn(
                                        boss_entity,
                                        Team::Enemy,
                                        bx,
                                        by,
                                        angle.cos() * speed,
                                        angle.sin() * speed,
                                        1.0,
                                        220,
                                        4.0,
                                    );
                                }
                                if pattern % 3 == 0 {
                                    for ring in 0..8 {
                                        let angle = pattern as f32 * 0.22
                                            + ring as f32 * std::f32::consts::TAU / 8.0;
                                        let _ = sr.bullets.spawn(
                                            boss_entity,
                                            Team::Enemy,
                                            bx,
                                            by,
                                            angle.cos() * speed * 0.82,
                                            angle.sin() * speed * 0.82,
                                            1.0,
                                            240,
                                            4.0,
                                        );
                                    }
                                }
                            } else {
                                let shots = 5;
                                let spread = 0.2_f32;
                                for shot in 0..shots {
                                    let angle: f32 = aim_angle
                                        + (shot as f32 - (shots - 1) as f32 * 0.5) * spread;
                                    let _ = sr.bullets.spawn(
                                        boss_entity,
                                        Team::Enemy,
                                        bx,
                                        by,
                                        angle.cos() * speed * 1.08,
                                        angle.sin() * speed * 1.08,
                                        1.0,
                                        220,
                                        4.0,
                                    );
                                }
                                let arms = 10;
                                for arm in 0..arms {
                                    let angle = pattern as f32 * 0.37
                                        + arm as f32 * std::f32::consts::TAU / arms as f32;
                                    let _ = sr.bullets.spawn(
                                        boss_entity,
                                        Team::Enemy,
                                        bx,
                                        by,
                                        angle.cos() * speed * 0.9,
                                        angle.sin() * speed * 0.9,
                                        1.0,
                                        240,
                                        4.0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Build the target list from alive enemies, boss and the player.
        sr.targets.clear();
        for enemy in &sr.enemies {
            if enemy.active {
                let Some((ex, ey, _, _)) = self.sim.entity_bounds(enemy.entity) else {
                    continue;
                };
                sr.targets.push(ShooterTarget {
                    id: enemy.entity,
                    team: Team::Enemy,
                    x: ex + 2.0,
                    y: ey + 2.0,
                    w: 28.0,
                    h: 28.0,
                    active: true,
                });
            }
        }
        if let Some(boss) = &sr.boss {
            if boss.active {
                if let Some((bx, by, _, _)) = self.sim.entity_bounds(boss.entity) {
                    sr.targets.push(ShooterTarget {
                        id: boss.entity,
                        team: Team::Enemy,
                        x: bx + 4.0,
                        y: by + 4.0,
                        w: 62.0,
                        h: 62.0,
                        active: true,
                    });
                }
            }
        }
        if let Some((px, py, pw, ph)) = self.sim.entity_bounds(player) {
            sr.targets.push(ShooterTarget {
                id: player,
                team: Team::Player,
                x: px,
                y: py,
                w: pw,
                h: ph,
                active: true,
            });
        }

        sr.bullets.step(sr.arena_w, sr.arena_h, &sr.targets);
        sr.pending_hits.clear();
        sr.pending_hits.extend_from_slice(sr.bullets.hits());

        for hit_index in 0..sr.pending_hits.len() {
            let hit = sr.pending_hits[hit_index];
            if hit.team == Team::Player {
                let mut boss_killed = false;
                let mut boss_phase_two = false;
                if let Some(enemy) = sr
                    .enemies
                    .iter_mut()
                    .find(|enemy| enemy.active && enemy.entity == hit.target)
                {
                    enemy.hp -= hit.damage;
                    enemy.flash = 6;
                    if enemy.hp <= 0.0 {
                        enemy.active = false;
                        let entity = enemy.entity;
                        self.sim.hide_entity(entity);
                        sr.score += 10.0;
                        sr.hit_stop = sr.hit_stop.max(2);
                        self.camera.trauma = (self.camera.trauma + 0.16).min(1.0);
                        self.shooter_sound("coin", 0.7);
                    } else {
                        self.camera.trauma = (self.camera.trauma + 0.04).min(1.0);
                    }
                } else if let Some(boss) = sr.boss.as_mut() {
                    if boss.active && boss.entity == hit.target {
                        boss.hp -= hit.damage;
                        boss.flash = 6;
                        self.camera.trauma = (self.camera.trauma + 0.05).min(1.0);
                        if let Some(boss_cfg) = &self.data.shooter_boss {
                            if boss.hp <= 0.0 {
                                boss_killed = true;
                            } else if boss.phase == 1 && boss.hp <= boss.max_hp * boss_cfg.phase2_at
                            {
                                boss_phase_two = true;
                            }
                        }
                    }
                }
                if boss_phase_two {
                    if let Some(boss) = sr.boss.as_mut() {
                        boss.phase = 2;
                        boss.fire_cd = 20;
                    }
                    sr.hit_stop = sr.hit_stop.max(8);
                    self.camera.trauma = 0.85;
                    self.set_number_variable(sr.boss_phase_idx, 2.0);
                    self.shooter_sound("hurt", 0.9);
                }
                if boss_killed {
                    if let Some(boss) = sr.boss.as_mut() {
                        boss.active = false;
                        boss.phase = 0;
                        let entity = boss.entity;
                        self.sim.hide_entity(entity);
                    }
                    sr.score += 100.0;
                    sr.phase = 4;
                    sr.victory_delay = 24;
                    sr.hit_stop = sr.hit_stop.max(10);
                    self.camera.trauma = 1.0;
                    self.shooter_sound("win", 0.9);
                }
            } else if hit.team == Team::Enemy && hit.target == player {
                self.shooter_damage_player(&mut sr, hit.damage, hit.x, hit.y);
            }
        }

        // Update pooled bullet visuals from the fixed bullet slots.
        let capacity = sr.bullet_visuals.len().min(sr.bullets.capacity());
        for index in 0..capacity {
            let visual = sr.bullet_visuals[index];
            let bullet = sr.bullets.bullets().get(index).copied();
            match bullet {
                Some(bullet) if bullet.active => {
                    self.sim
                        .set_entity_position(visual, bullet.x - 8.0, bullet.y - 8.0);
                }
                _ => self.sim.hide_entity(visual),
            }
        }

        self.set_number_variable(sr.score_idx, sr.score);
        self.shooter = Some(sr);
    }

    fn handle_puzzle_input(&mut self, pressed: u32) {
        if self.puzzle.is_none() {
            return;
        }
        for (bit, dx, dy) in [
            (pixia_physics::ACTION_UP, 0, -1),
            (pixia_physics::ACTION_DOWN, 0, 1),
            (pixia_physics::ACTION_LEFT, -1, 0),
            (pixia_physics::ACTION_RIGHT, 1, 0),
        ] {
            if pressed & bit != 0 {
                self.puzzle_move(dx, dy);
                break;
            }
        }
    }

    fn puzzle_move(&mut self, dx: i32, dy: i32) {
        let Some(mut pr) = self.puzzle.take() else {
            return;
        };
        let before = pr.block_on_target.clone();
        let moved = pr.game.try_move(dx, dy);
        if !moved {
            self.puzzle = Some(pr);
            return;
        }
        let mut newly_on_target = false;
        for index in 0..pr.game.state.blocks.len() {
            let now = pr.game.block_on_target(index);
            if now && !before.get(index).copied().unwrap_or(false) {
                newly_on_target = true;
            }
            if let Some(slot) = pr.block_on_target.get_mut(index) {
                *slot = now;
            }
        }
        pr.win_delay = if pr.game.solved { 10 } else { 0 };
        let moves = pr.game.moves;
        self.set_number_variable(pr.moves_idx, moves as f32);
        self.sync_puzzle_visuals(&pr);
        self.puzzle = Some(pr);
        if newly_on_target {
            self.run_rules(&BehaviourTrigger::OnBlockOnTarget, None, None, None);
        }
    }

    fn tick_puzzle(&mut self) {
        let Some(mut pr) = self.puzzle.take() else {
            return;
        };
        if pr.game.solved && pr.win_delay > 0 {
            pr.win_delay -= 1;
            if pr.win_delay == 0 && !self.goal_reached {
                let stars = pr.game.stars(pr.par_moves);
                let moves = pr.game.moves;
                self.set_number_variable(pr.moves_idx, moves as f32);
                self.set_number_variable(pr.stars_idx, stars as f32);
                if let Some(Some(index)) = pr.star_vars.get(pr.level_index).copied() {
                    let existing = match self.variables.get(index) {
                        Some(VariableValue::Number(value)) => *value,
                        _ => 0.0,
                    };
                    self.set_number_variable(Some(index), existing.max(stars as f32));
                }
                self.goal_reached = true;
            }
        }
        self.puzzle = Some(pr);
    }

    /// Undoes the last grid move (stage 22). Returns 1 when a move was undone.
    pub fn puzzle_undo(&mut self) -> u32 {
        let Some(mut pr) = self.puzzle.take() else {
            return 0;
        };
        if !pr.game.undo() {
            self.puzzle = Some(pr);
            return 0;
        }
        pr.win_delay = 0;
        self.goal_reached = false;
        for index in 0..pr.game.state.blocks.len() {
            let now = pr.game.block_on_target(index);
            if let Some(slot) = pr.block_on_target.get_mut(index) {
                *slot = now;
            }
        }
        let moves = pr.game.moves;
        self.set_number_variable(pr.moves_idx, moves as f32);
        self.set_number_variable(pr.stars_idx, 0.0);
        self.sync_puzzle_visuals(&pr);
        self.puzzle = Some(pr);
        1
    }

    /// Sets a numeric variable by index (used by the shell to restore the
    /// persisted runner best score from local storage).
    pub fn set_variable_number(&mut self, index: u32, value: f64) -> u32 {
        if !value.is_finite() {
            return 0;
        }
        if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index as usize) {
            *slot = value as f32;
            1
        } else {
            0
        }
    }

    pub fn set_input(&mut self, mask: u32) {
        self.input_mask = mask & ALL_ACTIONS;
        self.sim.set_input(mask);
    }

    /// Second deterministic input stream for local multiplayer (stage 46).
    pub fn set_input_p2(&mut self, mask: u32) {
        self.input_mask_p2 = mask & ALL_ACTIONS;
        self.sim.set_input_p2(mask);
    }

    pub fn start_replay_v2(&mut self) {
        self.replay_recording = true;
        self.replay_log.clear();
    }

    pub fn stop_replay_v2(&mut self) -> ReplayV2 {
        self.replay_recording = false;
        ReplayV2 {
            format_version: 2,
            seed: self.seed,
            tick_hz: pixia_physics::TICK_HZ,
            inputs: std::mem::take(&mut self.replay_log),
        }
    }

    pub fn replay_v2_json(&mut self) -> String {
        let replay = self.stop_replay_v2();
        serde_json::to_string(&replay).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn step(&mut self) -> u32 {
        if self.replay_recording {
            self.replay_log.push([self.input_mask, self.input_mask_p2]);
        }
        if self.paused {
            return self.sim.tick_hash();
        }
        if self.story_dialogue.is_some() {
            self.update_effects();
            self.update_camera();
            return self.sim.tick_hash();
        }
        if self.hit_stop_ticks > 0 {
            self.hit_stop_ticks -= 1;
            self.update_camera();
            return self.sim.tick_hash();
        }
        if let Some(shooter) = self.shooter.as_mut() {
            if shooter.hit_stop > 0 {
                shooter.hit_stop -= 1;
                self.update_camera();
                return self.sim.tick_hash();
            }
        }
        if self.damage_cooldown > 0 {
            self.damage_cooldown -= 1;
        }
        let previous = self.prev_input_mask;
        let current = self.input_mask;
        self.prev_input_mask = current;
        self.prev_input_mask_p2 = self.input_mask_p2;
        self.sim.step();
        self.update_story_facing();
        let events: Vec<SimEvent> = self.sim.events().to_vec();
        for event in &events {
            self.process_event(*event);
        }
        let pressed = current & !previous;
        self.handle_puzzle_input(pressed);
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
        self.process_pending_actions();
        self.update_ai();
        self.update_bosses();
        self.fire_timers();
        self.update_tweens();
        self.update_runner();
        self.tick_puzzle();
        self.update_shooter();
        self.flush_pending_deaths();
        if let Some(scene_index) = self.pending_scene.take() {
            self.switch_scene(scene_index);
        }
        self.update_effects();
        self.update_camera();
        self.update_animations();
        self.update_quests();
        self.update_interaction_prompt();
        self.sim.tick_hash()
    }

    fn build_machines(&self) -> Vec<MachineRuntime> {
        let animations = &self.data.animations;
        let mut out = Vec::new();
        for machine in &self.data.state_machines {
            let state_names: Vec<String> = machine
                .states
                .iter()
                .map(|state| state.name.clone())
                .collect();
            let state_anims: Vec<usize> = machine
                .states
                .iter()
                .map(|state| {
                    animations
                        .iter()
                        .position(|animation| animation.id == state.animation)
                        .unwrap_or(0)
                })
                .collect();
            let transitions: Vec<Vec<(usize, AnimationCondition)>> = machine
                .states
                .iter()
                .map(|state| {
                    state
                        .transitions
                        .iter()
                        .filter_map(|transition| {
                            state_names
                                .iter()
                                .position(|name| *name == transition.to)
                                .map(|to| (to, transition.condition.clone()))
                        })
                        .collect()
                })
                .collect();
            let current = state_names
                .iter()
                .position(|name| *name == machine.initial)
                .unwrap_or(0);
            let sheet_frame = state_anims
                .get(current)
                .and_then(|index| animations.get(*index))
                .and_then(|animation| animation.frames.first())
                .copied()
                .unwrap_or(0);
            out.push(MachineRuntime {
                owner: machine.owner.or(self.player_id),
                state_names,
                state_anims,
                transitions,
                initial: current,
                current,
                elapsed: 0,
                last_pos: None,
                sheet_frame,
            });
        }
        out
    }

    fn reset_animations(&mut self) {
        for machine in &mut self.machines {
            machine.current = machine.initial;
            machine.elapsed = 0;
            machine.last_pos = None;
            machine.sheet_frame = machine
                .state_anims
                .get(machine.current)
                .and_then(|index| self.data.animations.get(*index))
                .and_then(|animation| animation.frames.first())
                .copied()
                .unwrap_or(0);
        }
    }

    fn update_animations(&mut self) {
        let Self {
            sim,
            data,
            machines,
            anim_event_log,
            anim_event_serial,
            last_anim_event,
            input_mask,
            ..
        } = self;
        let mut tick_events: Vec<String> = Vec::new();
        for machine in machines.iter_mut() {
            let entity = machine.owner.and_then(|id| {
                sim.entities()
                    .iter()
                    .find(|entity| entity.id == id)
                    .copied()
            });
            let current = machine.current;
            let mut next = current;
            if let Some(list) = machine.transitions.get(current) {
                for (to, condition) in list {
                    if *to != current
                        && eval_condition(condition, entity.as_ref(), *input_mask, &tick_events)
                    {
                        next = *to;
                        break;
                    }
                }
            }
            if next != current {
                machine.current = next;
                machine.elapsed = 0;
                machine.last_pos = None;
            }
            let animation = machine
                .state_anims
                .get(machine.current)
                .and_then(|index| data.animations.get(*index));
            if let Some(animation) = animation {
                let pos = animation_position(animation, machine.elapsed);
                machine.sheet_frame = animation.frames.get(pos).copied().unwrap_or(0);
                if machine.last_pos != Some(pos) {
                    machine.last_pos = Some(pos);
                    for event in &animation.events {
                        if event.frame as usize == pos {
                            *anim_event_serial = anim_event_serial.wrapping_add(1);
                            *last_anim_event = event.kind.clone();
                            anim_event_log.push(event.kind.clone());
                            tick_events.push(event.kind.clone());
                        }
                    }
                }
            }
            machine.elapsed = machine.elapsed.saturating_add(1);
        }
    }

    pub fn animation_count(&self) -> usize {
        self.machines.len()
    }

    pub fn animation_owner(&self, index: usize) -> Option<Id> {
        self.machines.get(index).and_then(|machine| machine.owner)
    }

    pub fn animation_state_index(&self, index: usize) -> u32 {
        self.machines
            .get(index)
            .map(|machine| machine.current as u32)
            .unwrap_or(0)
    }

    pub fn animation_state_name(&self, index: usize) -> Option<&str> {
        self.machines
            .get(index)
            .and_then(|machine| machine.state_names.get(machine.current))
            .map(String::as_str)
    }

    pub fn animation_sheet_frame(&self, index: usize) -> u32 {
        self.machines
            .get(index)
            .map(|machine| machine.sheet_frame)
            .unwrap_or(0)
    }

    pub fn animation_frame_for_entity(&self, entity: Id) -> Option<u32> {
        self.machines
            .iter()
            .find(|machine| machine.owner == Some(entity))
            .map(|machine| machine.sheet_frame)
    }

    pub fn animation_event_log(&self) -> &[String] {
        &self.anim_event_log
    }

    pub fn animation_event_serial(&self) -> u32 {
        self.anim_event_serial
    }

    pub fn last_animation_event(&self) -> &str {
        &self.last_anim_event
    }

    fn setup_fx(&mut self) {
        for slot in &mut self.particles {
            slot.life = 0.0;
        }
        self.particle_cursor = 0;
        self.particle_count = 0;
        self.weather_accum = 0.0;
        self.flash_runtime.clear();
        self.flash_recent.clear();
        self.opacity_tweens.clear();
        self.scale_tweens.clear();
        self.squash_runtime.clear();
        self.fx_emitters.clear();
        self.fx_ids.clear();
        self.entity_fx.clear();
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            self.weather_settings = None;
            return;
        };
        self.weather_settings = scene.weather.clone();
        for entity in &scene.entities {
            self.fx_ids.push(entity.id);
            self.entity_fx.extend_from_slice(&[1.0, 0.0, 0.0, 0.0, 0.0]);
            if let Some(Component::ParticleEmitter(emitter)) = entity
                .components
                .iter()
                .find(|component| matches!(component, Component::ParticleEmitter(_)))
            {
                self.fx_emitters.push(FxEmitterRuntime {
                    entity: entity.id,
                    preset: emitter.preset,
                    rate: emitter.rate,
                    lifetime: emitter.lifetime,
                    speed: emitter.speed,
                    spread: emitter.spread,
                    size: emitter.size,
                    color: hex_rgb(&emitter.color),
                    active: emitter.active,
                    accum: 0.0,
                });
            }
        }
    }

    fn fx_rand(&mut self) -> f32 {
        self.fx_rng = self.fx_rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.fx_rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        ((z >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn fx_index(&self, id: Id) -> Option<usize> {
        self.fx_ids.iter().position(|item| *item == id)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_particle(
        &mut self,
        preset: ParticlePreset,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        life: f32,
        size: f32,
        color: [f32; 3],
        gravity: f32,
        drag: f32,
    ) {
        let index = self.particle_cursor % MAX_PARTICLES;
        self.particle_cursor = (self.particle_cursor + 1) % MAX_PARTICLES;
        let slot = &mut self.particles[index];
        let _ = preset;
        slot.x = x;
        slot.y = y;
        slot.vx = vx;
        slot.vy = vy;
        slot.age = 0.0;
        slot.life = life.max(0.05);
        slot.size = size.clamp(0.5, 64.0);
        slot.r = color[0];
        slot.g = color[1];
        slot.b = color[2];
        slot.gravity = gravity;
        slot.drag = drag;
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_preset_particle(
        &mut self,
        preset: ParticlePreset,
        x: f32,
        y: f32,
        speed: f32,
        spread_deg: f32,
        lifetime: f32,
        size: f32,
        color: [f32; 3],
    ) {
        let spread = spread_deg.clamp(0.0, 360.0).to_radians();
        let base = match preset {
            ParticlePreset::Explosion | ParticlePreset::Fireflies => 0.0,
            ParticlePreset::Sparkle => -std::f32::consts::FRAC_PI_2,
            ParticlePreset::Dust => -std::f32::consts::FRAC_PI_2,
            ParticlePreset::Rain | ParticlePreset::Snow => std::f32::consts::FRAC_PI_2,
        };
        let r = self.fx_rand();
        let angle = if matches!(
            preset,
            ParticlePreset::Explosion | ParticlePreset::Fireflies
        ) {
            r * std::f32::consts::TAU
        } else {
            base + (r - 0.5) * spread
        };
        let v = speed * (0.35 + 0.65 * self.fx_rand());
        let life = (lifetime * (0.6 + 0.4 * self.fx_rand())).clamp(0.05, 10.0);
        let shade = 0.8 + 0.35 * self.fx_rand();
        let c = [
            (color[0] * shade).min(1.0),
            (color[1] * shade).min(1.0),
            (color[2] * shade).min(1.0),
        ];
        let (gravity, drag) = match preset {
            ParticlePreset::Explosion => (240.0, 0.8),
            ParticlePreset::Sparkle => (90.0, 0.4),
            ParticlePreset::Dust => (-18.0, 1.6),
            ParticlePreset::Rain => (0.0, 0.0),
            ParticlePreset::Snow => (0.0, 0.2),
            ParticlePreset::Fireflies => (0.0, 1.4),
        };
        self.spawn_particle(
            preset,
            x,
            y,
            angle.cos() * v,
            angle.sin() * v,
            life,
            size,
            c,
            gravity,
            drag,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn burst_at(
        &mut self,
        preset: ParticlePreset,
        x: f32,
        y: f32,
        count: u32,
        speed: f32,
        lifetime: f32,
        spread_deg: f32,
    ) {
        let base = if self.particle_quality_low {
            (count / 2).max(1)
        } else {
            count
        };
        let color = preset_rgb(preset);
        let size = match preset {
            ParticlePreset::Explosion => 4.5,
            ParticlePreset::Sparkle => 3.0,
            ParticlePreset::Dust => 3.5,
            ParticlePreset::Rain => 2.0,
            ParticlePreset::Snow => 3.0,
            ParticlePreset::Fireflies => 3.0,
        };
        for _ in 0..base {
            self.spawn_preset_particle(preset, x, y, speed, spread_deg, lifetime, size, color);
        }
    }

    fn spawn_weather_particle(&mut self, kind: WeatherKind, wind: f32, width: f32, height: f32) {
        match kind {
            WeatherKind::Rain => {
                let x = self.fx_rand() * width;
                let vx = wind + (self.fx_rand() - 0.5) * 40.0;
                let vy = 520.0 + self.fx_rand() * 180.0;
                let life = ((height + 24.0) / vy.max(1.0)).clamp(0.2, 4.0);
                let c = preset_rgb(ParticlePreset::Rain);
                self.spawn_particle(
                    ParticlePreset::Rain,
                    x,
                    -8.0,
                    vx,
                    vy,
                    life,
                    2.0,
                    c,
                    0.0,
                    0.0,
                );
            }
            WeatherKind::Snow => {
                let x = self.fx_rand() * width;
                let vx = wind * 0.5 + (self.fx_rand() - 0.5) * 32.0;
                let vy = 46.0 + self.fx_rand() * 38.0;
                let life = ((height + 24.0) / vy.max(1.0)).clamp(1.0, 10.0);
                let c = preset_rgb(ParticlePreset::Snow);
                self.spawn_particle(
                    ParticlePreset::Snow,
                    x,
                    -8.0,
                    vx,
                    vy,
                    life,
                    3.0,
                    c,
                    0.0,
                    0.1,
                );
            }
            WeatherKind::Fireflies => {
                let x = self.fx_rand() * width;
                let y = 40.0 + self.fx_rand() * (height - 60.0).max(1.0);
                let vx = wind * 0.2 + (self.fx_rand() - 0.5) * 34.0;
                let vy = (self.fx_rand() - 0.5) * 24.0;
                let life = 2.0 + self.fx_rand() * 3.0;
                let c = preset_rgb(ParticlePreset::Fireflies);
                self.spawn_particle(
                    ParticlePreset::Fireflies,
                    x,
                    y,
                    vx,
                    vy,
                    life,
                    3.0,
                    c,
                    0.0,
                    1.2,
                );
            }
            WeatherKind::None => {}
        }
    }

    fn update_juice_fx(&mut self, dt: f32) {
        let _ = dt;
        let mut flashes = std::mem::take(&mut self.flash_runtime);
        for flash in &mut flashes {
            flash.remaining = flash.remaining.saturating_sub(1);
        }
        flashes.retain(|flash| flash.remaining > 0);
        self.flash_runtime = flashes;

        let mut opacity = std::mem::take(&mut self.opacity_tweens);
        for tween in &mut opacity {
            tween.elapsed = tween.elapsed.saturating_add(1);
            let t = (tween.elapsed as f32 / tween.total.max(1) as f32).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            let value = tween.from + (tween.to - tween.from) * smooth;
            if let Some(index) = self.fx_index(tween.entity) {
                self.entity_fx[index * FX_STRIDE] = value.clamp(0.0, 1.0);
            }
        }
        opacity.retain(|tween| tween.elapsed < tween.total.max(1));
        self.opacity_tweens = opacity;

        let mut scales = std::mem::take(&mut self.scale_tweens);
        for tween in &mut scales {
            tween.elapsed = tween.elapsed.saturating_add(1);
            let t = (tween.elapsed as f32 / tween.total.max(1) as f32).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            let sx = tween.from_x + (tween.to_x - tween.from_x) * smooth;
            let sy = tween.from_y + (tween.to_y - tween.from_y) * smooth;
            self.sim.set_entity_scale(tween.entity, sx, sy);
        }
        scales.retain(|tween| tween.elapsed < tween.total.max(1));
        self.scale_tweens = scales;

        let mut squashes = std::mem::take(&mut self.squash_runtime);
        for squash in &mut squashes {
            squash.elapsed = squash.elapsed.saturating_add(1);
            let total = squash.total.max(1);
            let t = (squash.elapsed as f32 / total as f32).clamp(0.0, 1.0);
            if squash.elapsed >= total {
                self.sim
                    .set_entity_scale(squash.entity, squash.base_x, squash.base_y);
            } else {
                let wave = (t * std::f32::consts::PI).sin();
                let sx = squash.base_x * (1.0 + squash.amount * wave);
                let sy = squash.base_y * (1.0 - squash.amount * wave);
                self.sim.set_entity_scale(squash.entity, sx, sy);
            }
        }
        squashes.retain(|squash| squash.elapsed < squash.total.max(1));
        self.squash_runtime = squashes;

        for index in 0..self.fx_ids.len() {
            let o = index * FX_STRIDE;
            self.entity_fx[o + 1] = 0.0;
            self.entity_fx[o + 2] = 0.0;
            self.entity_fx[o + 3] = 0.0;
            self.entity_fx[o + 4] = 0.0;
        }
        for flash in &self.flash_runtime {
            if let Some(index) = self.fx_index(flash.entity) {
                let mut alpha =
                    0.85 * (flash.remaining as f32 / flash.total.max(1) as f32).clamp(0.0, 1.0);
                if self.flash_limiter {
                    alpha = alpha.min(0.32);
                }
                let o = index * FX_STRIDE;
                self.entity_fx[o + 1] = flash.color[0];
                self.entity_fx[o + 2] = flash.color[1];
                self.entity_fx[o + 3] = flash.color[2];
                self.entity_fx[o + 4] = alpha;
            }
        }
    }

    fn update_effects(&mut self) {
        const DT: f32 = 1.0 / 60.0;
        for slot in &mut self.particles {
            if slot.life <= 0.0 {
                continue;
            }
            slot.age += DT;
            if slot.age >= slot.life {
                slot.life = 0.0;
                continue;
            }
            slot.vy += slot.gravity * DT;
            let drag = (1.0 - slot.drag * DT).clamp(0.0, 1.0);
            slot.vx *= drag;
            slot.vy *= drag;
            slot.x += slot.vx * DT;
            slot.y += slot.vy * DT;
        }
        self.update_juice_fx(DT);

        let quality = if self.particle_quality_low { 0.5 } else { 1.0 };
        let emitter_count = self.fx_emitters.len();
        for index in 0..emitter_count {
            let (entity, active, rate, accum) = {
                let emitter = &mut self.fx_emitters[index];
                if !emitter.active || emitter.rate <= 0.0 {
                    (emitter.entity, false, 0.0, 0.0)
                } else {
                    emitter.accum += emitter.rate * quality * DT;
                    let spawned = emitter.accum.floor().min(64.0) as u32;
                    emitter.accum -= spawned as f32;
                    (emitter.entity, spawned > 0, spawned as f32, 0.0)
                }
            };
            let _ = (rate, accum);
            if !active {
                continue;
            }
            let count = rate as u32;
            let Some((x, y, w, h)) = self.sim.entity_bounds(entity) else {
                continue;
            };
            let (preset, speed, spread, lifetime, size, color) = {
                let emitter = &self.fx_emitters[index];
                (
                    emitter.preset,
                    emitter.speed,
                    emitter.spread,
                    emitter.lifetime,
                    emitter.size,
                    emitter.color,
                )
            };
            for _ in 0..count {
                self.spawn_preset_particle(
                    preset,
                    x + w * 0.5,
                    y + h * 0.5,
                    speed,
                    spread,
                    lifetime,
                    size,
                    color,
                );
            }
        }

        if let Some(weather) = self.weather_settings.clone() {
            if weather.kind != WeatherKind::None && weather.intensity > 0.0 {
                let base_rate = match weather.kind {
                    WeatherKind::Rain => 70.0,
                    WeatherKind::Snow => 26.0,
                    WeatherKind::Fireflies => 11.0,
                    WeatherKind::None => 0.0,
                };
                self.weather_accum += base_rate * weather.intensity * quality * DT;
                let spawned = self.weather_accum.floor().min(64.0) as u32;
                self.weather_accum -= spawned as f32;
                let (width, height) = self
                    .data
                    .scenes
                    .get(self.active_scene)
                    .map(|scene| (scene.width.max(1.0), scene.height.max(1.0)))
                    .unwrap_or((960.0, 540.0));
                for _ in 0..spawned {
                    self.spawn_weather_particle(weather.kind, weather.wind, width, height);
                }
            }
        }

        let mut count = 0usize;
        for slot in &self.particles {
            if slot.life <= 0.0 || count >= MAX_PARTICLES {
                continue;
            }
            let t = (slot.age / slot.life).clamp(0.0, 1.0);
            let fade = (1.0 - t).clamp(0.0, 1.0);
            let size = if t < 0.25 {
                slot.size * (0.6 + 1.6 * t)
            } else {
                slot.size * (1.0 - 0.55 * (t - 0.25))
            };
            let o = count * PARTICLE_STRIDE;
            self.particle_export[o] = slot.x;
            self.particle_export[o + 1] = slot.y;
            self.particle_export[o + 2] = size.max(0.5);
            self.particle_export[o + 3] = slot.r;
            self.particle_export[o + 4] = slot.g;
            self.particle_export[o + 5] = slot.b;
            self.particle_export[o + 6] = fade;
            count += 1;
        }
        self.particle_count = count as u32;
    }

    pub fn particle_ptr(&self) -> *const f32 {
        self.particle_export.as_ptr()
    }

    pub fn particle_count(&self) -> u32 {
        self.particle_count
    }

    pub fn particle_export(&self) -> &[f32] {
        &self.particle_export[..self.particle_count as usize * PARTICLE_STRIDE]
    }

    pub fn fx_ptr(&self) -> *const f32 {
        self.entity_fx.as_ptr()
    }

    pub fn fx_count(&self) -> u32 {
        (self.entity_fx.len() / FX_STRIDE) as u32
    }

    pub fn fx_values(&self, id: Id) -> Option<[f32; FX_STRIDE]> {
        let index = self.fx_index(id)?;
        let o = index * FX_STRIDE;
        Some([
            self.entity_fx[o],
            self.entity_fx[o + 1],
            self.entity_fx[o + 2],
            self.entity_fx[o + 3],
            self.entity_fx[o + 4],
        ])
    }

    pub fn set_particle_quality(&mut self, low: bool) {
        self.particle_quality_low = low;
    }

    pub fn set_flash_limiter(&mut self, on: bool) {
        self.flash_limiter = on;
    }

    pub fn hit_stop_ticks(&self) -> u32 {
        self.hit_stop_ticks
    }

    pub fn spawn_preview_burst(&mut self, preset: ParticlePreset, x: f32, y: f32, count: u32) {
        self.burst_at(preset, x, y, count, 220.0, 1.2, 360.0);
    }

    fn setup_ai(&mut self) {
        self.ai_agents.clear();
        self.ai_bosses.clear();
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            self.ai_grid_cols = 1;
            self.ai_grid_rows = 1;
            self.ai_grid_head.clear();
            self.ai_grid_next.clear();
            return;
        };
        let cols = ((scene.width / AI_CELL_SIZE).ceil() as usize).max(1) + 1;
        let rows = ((scene.height / AI_CELL_SIZE).ceil() as usize).max(1) + 1;
        self.ai_grid_cols = cols;
        self.ai_grid_rows = rows;
        self.ai_grid_head.clear();
        self.ai_grid_head.resize(cols * rows, -1);
        let mut agents = Vec::new();
        let mut bosses = Vec::new();
        for entity in &scene.entities {
            let home = entity
                .components
                .iter()
                .find_map(|component| {
                    if let Component::Transform(transform) = component {
                        Some((transform.x, transform.y))
                    } else {
                        None
                    }
                })
                .unwrap_or((0.0, 0.0));
            for component in &entity.components {
                match component {
                    Component::EnemyAi(ai) => {
                        agents.push(AiAgentRuntime {
                            entity: entity.id,
                            preset: ai.preset,
                            perception_radius: ai.perception_radius,
                            speed: ai.speed,
                            difficulty: ai.difficulty,
                            attack_range: ai.attack_range,
                            attack_cooldown: ai.attack_cooldown_ticks,
                            projectile_speed: ai.projectile_speed,
                            line_of_sight: ai.line_of_sight,
                            projectile: ai.projectile,
                            waypoints: ai
                                .waypoints
                                .iter()
                                .map(|waypoint| (waypoint.x, waypoint.y))
                                .collect(),
                            home_x: home.0,
                            home_y: home.1,
                            waypoint_index: 0,
                            waypoint_forward: true,
                            direction: 1.0,
                            cached_vx: 0.0,
                            cached_vy: 0.0,
                            next_attack_tick: 0,
                            leap_until_tick: 0,
                            seen: false,
                        });
                    }
                    Component::BossPattern(pattern) => {
                        bosses.push(BossRuntime {
                            entity: entity.id,
                            phases: pattern.phases.clone(),
                            phase: 0,
                            cursor: 0,
                            next_tick: 0,
                        });
                    }
                    _ => {}
                }
            }
        }
        self.ai_grid_next.clear();
        self.ai_grid_next.resize(agents.len() + 1, -1);
        self.ai_agents = agents;
        self.ai_bosses = bosses;
        let mut bosses = std::mem::take(&mut self.ai_bosses);
        for boss in &mut bosses {
            let fraction = health_fraction(&self.health, boss.entity);
            boss.phase = active_boss_phase(&boss.phases, fraction);
        }
        self.ai_bosses = bosses;
    }

    fn fire_projectile(&mut self, shooter: Id, projectile: Id, speed: f32) -> bool {
        let body = self
            .data
            .scenes
            .get(self.active_scene)
            .and_then(|scene| scene.entities.iter().find(|entity| entity.id == projectile))
            .and_then(|entity| {
                entity.components.iter().find_map(|component| {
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
                })
            });
        let Some(player) = self.player_id else {
            return false;
        };
        let (Some((sx, sy, sw, sh)), Some((px, py, pw, ph))) = (
            self.sim.entity_bounds(shooter),
            self.sim.entity_bounds(player),
        ) else {
            return false;
        };
        let dx = (px + pw * 0.5) - (sx + sw * 0.5);
        let dy = (py + ph * 0.5) - (sy + sh * 0.5);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-4 {
            return false;
        }
        let start_x = sx + sw * 0.5 - body.map_or(16.0, |b| b.width * 0.5 + b.offset_x);
        let start_y = sy + sh * 0.5 - body.map_or(16.0, |b| b.height * 0.5 + b.offset_y);
        self.collected.retain(|id| *id != projectile);
        self.destroyed.retain(|id| *id != projectile);
        self.sim
            .respawn_entity(projectile, start_x, start_y, body, None);
        let s = speed.max(0.0);
        self.sim
            .set_velocity_xy(projectile, dx / len * s, dy / len * s);
        true
    }

    fn reverse_ai_direction(&mut self, id: Id) {
        if let Some(agent) = self.ai_agents.iter_mut().find(|agent| agent.entity == id) {
            agent.direction = -agent.direction;
            agent.cached_vx = -agent.cached_vx;
            agent.cached_vy = -agent.cached_vy;
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn update_ai(&mut self) {
        if self.ai_agents.is_empty() {
            return;
        }
        let mut agents = std::mem::take(&mut self.ai_agents);
        let mut head = std::mem::take(&mut self.ai_grid_head);
        let mut next = std::mem::take(&mut self.ai_grid_next);
        let cols = self.ai_grid_cols.max(1);
        let rows = self.ai_grid_rows.max(1);
        let cells = cols * rows;
        if head.len() < cells {
            head.resize(cells, -1);
        }
        for slot in head.iter_mut().take(cells) {
            *slot = -1;
        }
        if head.len() > cells {
            head.truncate(cells);
        }
        if next.len() < agents.len() + 1 {
            next.resize(agents.len() + 1, -1);
        }
        for slot in next.iter_mut() {
            *slot = -1;
        }
        let player_node = agents.len() as i32;
        let cell_of = |x: f32, y: f32| -> usize {
            let cx = ((x / AI_CELL_SIZE).floor() as i32).clamp(0, cols as i32 - 1) as usize;
            let cy = ((y / AI_CELL_SIZE).floor() as i32).clamp(0, rows as i32 - 1) as usize;
            cy * cols + cx
        };
        for (index, agent) in agents.iter().enumerate() {
            if let Some((x, y, w, h)) = self.sim.entity_bounds(agent.entity) {
                if x < -5000.0 {
                    continue;
                }
                let slot = cell_of(x + w * 0.5, y + h * 0.5);
                next[index] = head[slot];
                head[slot] = index as i32;
            }
        }
        let player_pos = self.player_id.and_then(|player| {
            self.sim
                .entity_bounds(player)
                .map(|(x, y, w, h)| (x + w * 0.5, y + h * 0.5))
        });
        if let Some((px, py)) = player_pos {
            let slot = cell_of(px, py);
            next[player_node as usize] = head[slot];
            head[slot] = player_node;
        }
        let tick = self.tick_count();
        let topdown = self.sim.is_top_down();
        let global_difficulty = self.data.difficulty;
        for index in 0..agents.len() {
            let entity = agents[index].entity;
            let Some((ax, ay, aw, ah)) = self.sim.entity_bounds(entity) else {
                continue;
            };
            if ax < -5000.0 {
                continue;
            }
            let cx = ax + aw * 0.5;
            let cy = ay + ah * 0.5;
            if !topdown {
                let vx = agents[index].cached_vx;
                self.sim.set_velocity_x(entity, vx);
            } else {
                let vx = agents[index].cached_vx;
                let vy = agents[index].cached_vy;
                self.sim.set_velocity_xy(entity, vx, vy);
            }
            if (index as u64) % AI_STAGGER != tick % AI_STAGGER {
                continue;
            }
            let effective = (global_difficulty * agents[index].difficulty).clamp(0.25, 4.0);
            let speed = agents[index].speed * effective;
            let perception = agents[index].perception_radius;
            let line_of_sight = agents[index].line_of_sight;
            let player_delta = player_pos.map(|(px, py)| (px - cx, py - cy));
            let player_dist = player_delta
                .map(|(dx, dy)| (dx * dx + dy * dy).sqrt())
                .unwrap_or(f32::INFINITY);
            let seen = if let Some((dx, dy)) = player_delta {
                if player_dist <= perception
                    && spatial_query_player(
                        cx,
                        cy,
                        perception,
                        head.as_slice(),
                        next.as_slice(),
                        cols,
                        rows,
                        player_node,
                        player_pos.unwrap_or((0.0, 0.0)),
                    )
                {
                    if line_of_sight {
                        line_of_sight_clear(&self.sim, cx, cy, cx + dx, cy + dy)
                    } else {
                        true
                    }
                } else {
                    false
                }
            } else {
                false
            };
            agents[index].seen = seen;
            if agents[index].leap_until_tick > tick {
                continue;
            }
            let preset = agents[index].preset;
            let attack_range = agents[index].attack_range;
            let cooldown_ticks = ((agents[index].attack_cooldown as f32) / effective)
                .round()
                .max(1.0) as u64;
            let mut vx = 0.0_f32;
            let mut vy = 0.0_f32;
            let mut jumped = false;
            match preset {
                AiPreset::Patrol => {
                    if seen {
                        move_towards(
                            topdown,
                            cx,
                            cy,
                            cx + player_delta.map(|d| d.0).unwrap_or(0.0),
                            cy + player_delta.map(|d| d.1).unwrap_or(0.0),
                            speed,
                            &mut vx,
                            &mut vy,
                        );
                    } else if !agents[index].waypoints.is_empty() {
                        let count = agents[index].waypoints.len();
                        let mut target_index = agents[index].waypoint_index.min(count - 1);
                        let target = agents[index].waypoints[target_index];
                        let reached = if topdown {
                            ((target.0 - cx).powi(2) + (target.1 - cy).powi(2)).sqrt() < 14.0
                        } else {
                            (target.0 - cx).abs() < 10.0
                        };
                        if reached {
                            if agents[index].waypoint_forward {
                                if target_index + 1 >= count {
                                    agents[index].waypoint_forward = false;
                                    target_index = target_index.saturating_sub(1);
                                } else {
                                    target_index += 1;
                                }
                            } else if target_index == 0 {
                                agents[index].waypoint_forward = true;
                                if count > 1 {
                                    target_index = 1;
                                }
                            } else {
                                target_index -= 1;
                            }
                            agents[index].waypoint_index = target_index;
                        }
                        let target = agents[index].waypoints[target_index];
                        move_towards(topdown, cx, cy, target.0, target.1, speed, &mut vx, &mut vy);
                    } else {
                        let mut direction = agents[index].direction;
                        if direction == 0.0 {
                            direction = 1.0;
                        }
                        let wall_x = if direction > 0.0 {
                            cx + aw * 0.5 + 3.0
                        } else {
                            cx - aw * 0.5 - 3.0
                        };
                        let foot_x = if direction > 0.0 {
                            cx + aw * 0.5 + 6.0
                        } else {
                            cx - aw * 0.5 - 6.0
                        };
                        let blocked = self.sim.is_solid_at(wall_x, cy)
                            || (!topdown && !self.sim.is_solid_at(foot_x, ay + ah + 4.0));
                        if blocked {
                            direction = -direction;
                        }
                        agents[index].direction = direction;
                        vx = direction * speed;
                    }
                }
                AiPreset::Chase => {
                    if seen {
                        move_towards(
                            topdown,
                            cx,
                            cy,
                            cx + player_delta.map(|d| d.0).unwrap_or(0.0),
                            cy + player_delta.map(|d| d.1).unwrap_or(0.0),
                            speed,
                            &mut vx,
                            &mut vy,
                        );
                    }
                }
                AiPreset::Flee => {
                    if seen {
                        if topdown {
                            if player_dist > 1e-3 {
                                let (dx, dy) = player_delta.unwrap_or((0.0, 0.0));
                                vx = -dx / player_dist * speed;
                                vy = -dy / player_dist * speed;
                            }
                        } else {
                            let dx = player_delta.map(|d| d.0).unwrap_or(0.0);
                            vx = if dx > 0.0 { -speed } else { speed };
                        }
                    }
                }
                AiPreset::Guard => {
                    let home_dist = ((agents[index].home_x - cx).powi(2)
                        + (agents[index].home_y - cy).powi(2))
                    .sqrt();
                    if seen && home_dist <= perception.max(80.0) {
                        move_towards(
                            topdown,
                            cx,
                            cy,
                            cx + player_delta.map(|d| d.0).unwrap_or(0.0),
                            cy + player_delta.map(|d| d.1).unwrap_or(0.0),
                            speed,
                            &mut vx,
                            &mut vy,
                        );
                    } else if home_dist > 4.0 {
                        move_towards(
                            topdown,
                            cx,
                            cy,
                            agents[index].home_x,
                            agents[index].home_y,
                            speed,
                            &mut vx,
                            &mut vy,
                        );
                    }
                }
                AiPreset::Shoot => {
                    if seen {
                        if player_dist > attack_range.max(40.0) * 2.0 {
                            move_towards(
                                topdown,
                                cx,
                                cy,
                                cx + player_delta.map(|d| d.0).unwrap_or(0.0),
                                cy + player_delta.map(|d| d.1).unwrap_or(0.0),
                                speed * 0.8,
                                &mut vx,
                                &mut vy,
                            );
                        }
                        if tick >= agents[index].next_attack_tick {
                            agents[index].next_attack_tick = tick + cooldown_ticks;
                            if let Some(projectile) = agents[index].projectile {
                                self.fire_projectile(
                                    entity,
                                    projectile,
                                    agents[index].projectile_speed * effective,
                                );
                            }
                        }
                    }
                }
                AiPreset::Leap => {
                    if seen {
                        move_towards(
                            topdown,
                            cx,
                            cy,
                            cx + player_delta.map(|d| d.0).unwrap_or(0.0),
                            cy + player_delta.map(|d| d.1).unwrap_or(0.0),
                            speed,
                            &mut vx,
                            &mut vy,
                        );
                        if tick >= agents[index].next_attack_tick
                            && player_dist <= perception.max(attack_range)
                        {
                            agents[index].next_attack_tick = tick + cooldown_ticks;
                            if topdown {
                                if player_dist > 1e-3 {
                                    let (dx, dy) = player_delta.unwrap_or((0.0, 0.0));
                                    vx = dx / player_dist * speed * 2.8;
                                    vy = dy / player_dist * speed * 2.8;
                                }
                                agents[index].leap_until_tick = tick + 14;
                            } else {
                                jumped = true;
                            }
                        }
                    }
                }
            }
            agents[index].cached_vx = vx;
            agents[index].cached_vy = vy;
            if jumped {
                self.sim
                    .apply_jump(entity, (420.0 * effective.sqrt()).clamp(200.0, 800.0));
            }
            if topdown {
                self.sim.set_velocity_xy(entity, vx, vy);
            } else {
                self.sim.set_velocity_x(entity, vx);
            }
        }
        self.ai_agents = agents;
        self.ai_grid_head = head;
        self.ai_grid_next = next;
    }

    fn update_bosses(&mut self) {
        if self.ai_bosses.is_empty() {
            return;
        }
        let mut bosses = std::mem::take(&mut self.ai_bosses);
        let tick = self.tick_count();
        for boss in &mut bosses {
            let fraction = health_fraction(&self.health, boss.entity);
            let active = active_boss_phase(&boss.phases, fraction);
            if active != boss.phase {
                boss.phase = active;
                boss.cursor = 0;
                boss.next_tick = tick.saturating_add(1);
            }
            let Some(phase) = boss.phases.get(boss.phase) else {
                continue;
            };
            if tick < boss.next_tick {
                continue;
            }
            let interval = u64::from(phase.interval_ticks.max(1));
            if phase.cards.is_empty() {
                boss.next_tick = tick.saturating_add(interval);
                continue;
            }
            let count = phase.cards.len();
            let card = &phase.cards[boss.cursor % count];
            self.apply_action(Some(boss.entity), &card.action, Some(boss.entity), None);
            boss.cursor = (boss.cursor + 1) % count;
            boss.next_tick = tick.saturating_add(interval);
        }
        self.ai_bosses = bosses;
    }

    pub fn damage_entity(&mut self, entity: Id, amount: f32) -> bool {
        if !amount.is_finite() || amount <= 0.0 {
            return false;
        }
        if let Some((_, hp, _)) = self.health.iter_mut().find(|(id, _, _)| *id == entity) {
            if *hp <= 0.0 {
                return false;
            }
            *hp = (*hp - amount).max(0.0);
            if *hp <= 0.0 && !self.pending_deaths.contains(&entity) {
                self.pending_deaths.push(entity);
            }
            return true;
        }
        false
    }

    pub fn ai_count(&self) -> u32 {
        self.ai_agents.len() as u32
    }

    pub fn first_ai_position(&self) -> (f32, f32) {
        self.ai_agents
            .first()
            .and_then(|agent| self.sim.entity_bounds(agent.entity))
            .map(|(x, y, _, _)| (x, y))
            .unwrap_or((0.0, 0.0))
    }

    pub fn first_boss_phase(&self) -> u32 {
        self.ai_bosses
            .first()
            .map(|boss| boss.phase as u32 + 1)
            .unwrap_or(0)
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
        self.input_mask_p2 = 0;
        self.prev_input_mask_p2 = 0;
        self.sim.set_input(0);
        self.sim.set_input_p2(0);
        self.damage_cooldown = 0;
        self.paused = false;
        self.story_dialogue = None;
        self.story_prompt_npc = None;
        self.rng_state = self.seed ^ 0x9e37_79b9_7f4a_7c15 ^ scene_index as u64;
        self.rule_depth = 0;
        self.pending_triggers.clear();
        self.pending_actions.clear();
        self.tweens.clear();
        self.timers_fired.clear();
        let timer_slots: usize = self
            .data
            .behaviours
            .iter()
            .map(|item| item.rules.len())
            .sum();
        self.timers_fired.resize(timer_slots, false);
        self.reset_animations();
        self.reset_camera();
        self.reset_emitters();
        self.setup_runner();
        self.setup_puzzle();
        self.setup_shooter();
        self.setup_ai();
        self.setup_fx();
        self.hit_stop_ticks = 0;
        self.firing = false;
        self.run_rules(&BehaviourTrigger::OnStart, None, None, None);
        self.flush_pending_deaths();
        self.pending_scene = None;
        self.update_quests();
        self.update_interaction_prompt();
    }

    fn reset_camera(&mut self) {
        let settings = self
            .data
            .scenes
            .get(self.active_scene)
            .map(|scene| scene.camera.clone())
            .unwrap_or_default();
        self.camera = CameraRuntime {
            x: 0.0,
            y: 0.0,
            zoom: settings.zoom,
            trauma: 0.0,
            shake_x: 0.0,
            shake_y: 0.0,
            shake_decay_override: None,
            pan: None,
            zoom_tween: None,
            zoom_override: None,
            follow_override: None,
        };
    }

    fn reset_emitters(&mut self) {
        self.emitters.clear();
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            return;
        };
        for entity in &scene.entities {
            if let Some(Component::SoundEmitter(emitter)) = entity
                .components
                .iter()
                .find(|component| matches!(component, Component::SoundEmitter(_)))
            {
                let volume = emitter.volume.clamp(0.0, 1.0);
                self.emitters.push(EmitterRuntime {
                    id: entity.id,
                    clip: emitter.clip.clone(),
                    volume,
                    looping: emitter.looping,
                    spatial: emitter.spatial,
                    pan: 0.0,
                    out_volume: volume,
                });
            }
        }
    }

    fn resolve_follow_target(&self, target: &str) -> Option<Option<Id>> {
        let trimmed = target.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("player") {
            return Some(None);
        }
        if let Ok(raw) = trimmed.parse::<u64>() {
            return Some(Some(Id(raw)));
        }
        for (id, tags) in &self.entity_tags {
            if tags.iter().any(|tag| tag.eq_ignore_ascii_case(trimmed)) {
                return Some(Some(*id));
            }
        }
        if let Some(scene) = self.data.scenes.get(self.active_scene) {
            for entity in &scene.entities {
                if entity
                    .name
                    .to_ascii_lowercase()
                    .contains(&trimmed.to_ascii_lowercase())
                {
                    return Some(Some(entity.id));
                }
            }
        }
        None
    }

    fn update_camera(&mut self) {
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            return;
        };
        let settings = scene.camera.clone();
        let scene_w = scene.width;
        let scene_h = scene.height;
        let follow_id = self.camera.follow_override.or(self.player_id);
        let follow_entity = follow_id.and_then(|id| {
            if self.destroyed.contains(&id) {
                None
            } else {
                self.sim.entities().iter().find(|e| e.id == id).copied()
            }
        });

        // Weighted focus: CameraTarget entities blend into the camera centre;
        // the followed entity always contributes weight 1 unless it has its own
        // CameraTarget component.
        let mut sum_x = 0.0_f32;
        let mut sum_y = 0.0_f32;
        let mut sum_w = 0.0_f32;
        let mut follow_has_target = false;
        let mut follow_lookahead = settings.lookahead;
        for baked in &scene.entities {
            let Some(target) = baked
                .components
                .iter()
                .find_map(|component| match component {
                    Component::CameraTarget(target) => Some(target),
                    _ => None,
                })
            else {
                continue;
            };
            if Some(baked.id) == follow_id {
                follow_has_target = true;
                follow_lookahead = target.lookahead.clamp(0.0, 500.0);
            }
            if target.weight <= 0.0 || self.destroyed.contains(&baked.id) {
                continue;
            }
            let Some(entity) = self.sim.entities().iter().find(|e| e.id == baked.id) else {
                continue;
            };
            let (cx, cy) = entity_center(entity);
            sum_x += cx * target.weight;
            sum_y += cy * target.weight;
            sum_w += target.weight;
        }
        if let Some(entity) = follow_entity {
            if !follow_has_target {
                let (cx, cy) = entity_center(&entity);
                sum_x += cx;
                sum_y += cy;
                sum_w += 1.0;
            }
        }
        let p2_entity = self
            .sim
            .entities()
            .iter()
            .find(|entity| entity.player_slot == 1 && !self.destroyed.contains(&entity.id))
            .copied();
        if let Some(entity) = p2_entity {
            let (cx, cy) = entity_center(&entity);
            sum_x += cx;
            sum_y += cy;
            sum_w += 1.0;
        }
        let focus = if sum_w > 0.0 {
            Some((sum_x / sum_w, sum_y / sum_w))
        } else {
            None
        };
        let zone_reference = follow_entity.map(|entity| entity_center(&entity)).or(focus);

        // Evaluate zoom from overrides / tweens / zoom zones.
        let mut target_zoom = self.camera.zoom_override.unwrap_or(settings.zoom);
        if self.camera.zoom_override.is_none()
            && self.camera.zoom_tween.is_none()
            && !settings.zoom_zones.is_empty()
        {
            if let Some((cx, cy)) = zone_reference {
                for zone in &settings.zoom_zones {
                    if cx >= zone.x
                        && cx <= zone.x + zone.width
                        && cy >= zone.y
                        && cy <= zone.y + zone.height
                    {
                        target_zoom = zone.zoom;
                        break;
                    }
                }
            }
        }
        if let (Some(p1), Some(p2)) = (follow_entity, p2_entity) {
            if self.camera.zoom_override.is_none() && self.camera.zoom_tween.is_none() {
                let (x1, y1) = entity_center(&p1);
                let (x2, y2) = entity_center(&p2);
                let span_x = (x1 - x2).abs() + 320.0;
                let span_y = (y1 - y2).abs() + 220.0;
                let fit = (CAMERA_VIEW_WIDTH / span_x)
                    .min(CAMERA_VIEW_HEIGHT / span_y)
                    .clamp(0.25, settings.zoom.max(0.25));
                target_zoom = fit;
            }
        }
        if let Some(mut tween) = self.camera.zoom_tween.take() {
            tween.elapsed = tween.elapsed.saturating_add(1);
            let t = if tween.total == 0 {
                1.0
            } else {
                (tween.elapsed as f32 / tween.total as f32).clamp(0.0, 1.0)
            };
            let smooth = t * t * (3.0 - 2.0 * t);
            self.camera.zoom = tween.from + (tween.to - tween.from) * smooth;
            if t < 1.0 {
                self.camera.zoom_tween = Some(tween);
            } else {
                self.camera.zoom = tween.to;
                self.camera.zoom_override = Some(tween.to);
            }
        } else {
            let zoom_k = (settings.stiffness * FIXED_DT).clamp(0.0, 1.0);
            self.camera.zoom += (target_zoom - self.camera.zoom) * zoom_k;
        }
        let view_w = CAMERA_VIEW_WIDTH / self.camera.zoom.max(0.01);
        let view_h = CAMERA_VIEW_HEIGHT / self.camera.zoom.max(0.01);

        let panning = self.camera.pan.is_some();
        if let Some(mut pan) = self.camera.pan.take() {
            pan.elapsed = pan.elapsed.saturating_add(1);
            let t = if pan.total == 0 {
                1.0
            } else {
                (pan.elapsed as f32 / pan.total as f32).clamp(0.0, 1.0)
            };
            let smooth = t * t * (3.0 - 2.0 * t);
            self.camera.x = pan.from_x + (pan.to_x - pan.from_x) * smooth;
            self.camera.y = pan.from_y + (pan.to_y - pan.from_y) * smooth;
            if t < 1.0 {
                self.camera.pan = Some(pan);
            }
        }

        if !panning && settings.follow && !(settings.room_mode && !scene.rooms.is_empty()) {
            if let Some((cx, cy)) = focus {
                let vx = follow_entity.map_or(0.0, |entity| entity.vx);
                let lookahead = (vx * 0.18).clamp(-follow_lookahead, follow_lookahead);
                let desired_cx = cx + lookahead;
                let desired_cy = cy;
                let cam_cx = self.camera.x + view_w * 0.5;
                let cam_cy = self.camera.y + view_h * 0.5;
                let dz_x = view_w * settings.deadzone_x;
                let dz_y = view_h * settings.deadzone_y;
                let mut goal_x = self.camera.x;
                let mut goal_y = self.camera.y;
                let dx = desired_cx - cam_cx;
                if dx > dz_x {
                    goal_x += dx - dz_x;
                } else if dx < -dz_x {
                    goal_x += dx + dz_x;
                }
                let dy = desired_cy - cam_cy;
                if dy > dz_y {
                    goal_y += dy - dz_y;
                } else if dy < -dz_y {
                    goal_y += dy + dz_y;
                }
                let k = (settings.stiffness * FIXED_DT).clamp(0.0, 1.0);
                self.camera.x += (goal_x - self.camera.x) * k;
                self.camera.y += (goal_y - self.camera.y) * k;
            }
        }

        if !panning && settings.room_mode && !scene.rooms.is_empty() {
            if let Some((cx, cy)) = zone_reference.or(focus) {
                let room = scene
                    .rooms
                    .iter()
                    .find(|room| {
                        cx >= room.x
                            && cx <= room.x + room.width
                            && cy >= room.y
                            && cy <= room.y + room.height
                    })
                    .unwrap_or(&scene.rooms[0]);
                let target_x = if room.width <= view_w {
                    room.x + (room.width - view_w) * 0.5
                } else {
                    (cx - view_w * 0.5).clamp(room.x, room.x + room.width - view_w)
                };
                let target_y = if room.height <= view_h {
                    room.y + (room.height - view_h) * 0.5
                } else {
                    (cy - view_h * 0.5).clamp(room.y, room.y + room.height - view_h)
                };
                let k = (settings.stiffness * FIXED_DT).clamp(0.0, 1.0);
                self.camera.x += (target_x - self.camera.x) * k;
                self.camera.y += (target_y - self.camera.y) * k;
            }
        }

        if settings.bounds {
            let mut max_x = (scene_w - view_w).max(0.0);
            let mut max_y = (scene_h - view_h).max(0.0);
            if self.runner.is_some() {
                // Runner chunks extend past the editor scene bounds forever.
                max_x = 190_000.0;
            }
            if settings.pixel_perfect {
                // Pixel-perfect rounding must never push the view past the scene.
                max_x = max_x.floor();
                max_y = max_y.floor();
            }
            self.camera.x = self.camera.x.clamp(0.0, max_x);
            self.camera.y = self.camera.y.clamp(0.0, max_y);
        }

        // Trauma-based shake decays linearly and is seeded by the fixed tick.
        if self.camera.trauma > 0.0 {
            let decay = self
                .camera
                .shake_decay_override
                .unwrap_or(settings.shake_decay)
                .max(0.0);
            self.camera.trauma = (self.camera.trauma - decay * FIXED_DT).max(0.0);
            if self.camera.trauma <= 0.0 {
                self.camera.shake_decay_override = None;
            }
        }
        if self.camera.trauma > 0.0 {
            let amplitude = 10.0 * self.camera.trauma * self.camera.trauma;
            let phase = self.tick_count() as f32 * 1.7;
            self.camera.shake_x = phase.sin() * amplitude;
            self.camera.shake_y = (phase * 1.31 + 0.7).cos() * amplitude;
        } else {
            self.camera.shake_x = 0.0;
            self.camera.shake_y = 0.0;
        }

        // Positional sound emitters pan/attenuate relative to the view.
        let cam_cx = self.camera.x + view_w * 0.5;
        let half_view = (view_w * 0.5).max(1.0);
        let sim_entities = self.sim.entities();
        for emitter in self.emitters.iter_mut() {
            if self.destroyed.contains(&emitter.id) {
                emitter.out_volume = 0.0;
                continue;
            }
            let Some(entity) = sim_entities.iter().find(|entity| entity.id == emitter.id) else {
                emitter.out_volume = 0.0;
                continue;
            };
            if emitter.spatial {
                let (cx, _) = entity_center(entity);
                let pan = ((cx - cam_cx) / half_view).clamp(-1.0, 1.0);
                emitter.pan = pan;
                emitter.out_volume = emitter.volume * (1.0 - 0.45 * pan.abs()).max(0.15);
            } else {
                emitter.pan = 0.0;
                emitter.out_volume = emitter.volume;
            }
        }
    }

    pub fn camera_pixel_perfect(&self) -> bool {
        self.data
            .scenes
            .get(self.active_scene)
            .is_none_or(|scene| scene.camera.pixel_perfect)
    }

    pub fn camera_x(&self) -> f32 {
        if self.camera_pixel_perfect() {
            self.camera.x.round()
        } else {
            self.camera.x
        }
    }

    pub fn camera_y(&self) -> f32 {
        if self.camera_pixel_perfect() {
            self.camera.y.round()
        } else {
            self.camera.y
        }
    }

    pub fn camera_zoom(&self) -> f32 {
        self.camera.zoom
    }

    pub fn camera_shake_x(&self) -> f32 {
        // Shake is an effect, not camera travel: keep it continuous so light
        // shakes stay visible even with pixel-perfect camera rounding.
        self.camera.shake_x
    }

    pub fn camera_shake_y(&self) -> f32 {
        self.camera.shake_y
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
                self.reverse_ai_direction(event.entity);
            }
            SimEventKind::Grounded => {
                if Some(event.entity) == self.player_id {
                    if let Some((x, y, w, h)) = self.sim.entity_bounds(event.entity) {
                        self.burst_at(
                            ParticlePreset::Dust,
                            x + w * 0.5,
                            y + h,
                            6,
                            55.0,
                            0.4,
                            180.0,
                        );
                    }
                }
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
                self.reverse_ai_direction(event.entity);
                self.reverse_ai_direction(event.other);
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
                    if pair
                        .iter()
                        .any(|id| self.tags_of(*id).iter().any(|tag| tag == "checkpoint"))
                    {
                        self.checkpoint_serial = self.checkpoint_serial.wrapping_add(1).max(1);
                    }
                    for id in pair {
                        if self.collectibles.contains(&id) && !self.collected.contains(&id) {
                            self.collected.push(id);
                            if let Some((x, y, w, h)) = self.sim.entity_bounds(id) {
                                self.burst_at(
                                    ParticlePreset::Sparkle,
                                    x + w * 0.5,
                                    y + h * 0.5,
                                    12,
                                    180.0,
                                    0.55,
                                    360.0,
                                );
                            }
                            let other = if id == event.entity {
                                event.other
                            } else {
                                event.entity
                            };
                            let slot = self
                                .sim
                                .entities()
                                .iter()
                                .find(|entity| entity.id == other)
                                .map(|entity| entity.player_slot)
                                .unwrap_or(0);
                            let score_var = if slot == 1 { "p2_score" } else { "p1_score" };
                            self.add_named_variable(score_var, 1.0);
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
        let now = self.tick_count();
        let mut delay_ticks: u64 = 0;
        for behaviour in &behaviours {
            if let Some(allowed) = owners {
                if let Some(owner) = behaviour.owner {
                    if !allowed.contains(&owner) {
                        continue;
                    }
                }
            }
            if behaviour.script.is_some() && self.script_events.len() < 512 {
                self.script_events.push_back(ScriptTriggerEvent {
                    behaviour: behaviour.id,
                    trigger: trigger.clone(),
                    entity: event_entity,
                    other: event_other,
                    tick: now,
                });
            }
            for rule in &behaviour.rules {
                if rule.trigger == *trigger {
                    if let BehaviourAction::Wait { seconds } = &rule.action {
                        delay_ticks =
                            delay_ticks.saturating_add((seconds * 60.0).round().max(0.0) as u64);
                        continue;
                    }
                    if delay_ticks > 0 {
                        self.pending_actions.push(PendingAction {
                            owner: behaviour.owner,
                            event_entity,
                            action: rule.action.clone(),
                            execute_tick: now.saturating_add(delay_ticks),
                        });
                    } else {
                        self.apply_action(behaviour.owner, &rule.action, event_entity, event_other);
                    }
                }
            }
        }
        self.behaviours = behaviours;
        if self.rule_depth == 0 {
            while let Some(next) = self.pending_triggers.pop_front() {
                if self.rule_depth >= 12 {
                    self.pending_triggers.clear();
                    break;
                }
                self.rule_depth += 1;
                self.run_rules(&next, None, None, None);
                self.rule_depth -= 1;
            }
        }
    }

    fn process_pending_actions(&mut self) {
        if self.pending_actions.is_empty() {
            return;
        }
        let now = self.tick_count();
        let mut ready: Vec<PendingAction> = Vec::new();
        let mut waiting: Vec<PendingAction> = Vec::new();
        for pending in self.pending_actions.drain(..) {
            if pending.execute_tick <= now {
                ready.push(pending);
            } else {
                waiting.push(pending);
            }
        }
        self.pending_actions = waiting;
        for pending in ready {
            self.apply_action(pending.owner, &pending.action, pending.event_entity, None);
            if self.rule_depth == 0 {
                while let Some(next) = self.pending_triggers.pop_front() {
                    if self.rule_depth >= 12 {
                        self.pending_triggers.clear();
                        break;
                    }
                    self.rule_depth += 1;
                    self.run_rules(&next, None, None, None);
                    self.rule_depth -= 1;
                }
            }
        }
    }

    fn fire_timers(&mut self) {
        let now = self.tick_count();
        let mut due: Vec<(Option<Id>, BehaviourAction)> = Vec::new();
        if self.timers_fired.len()
            < self
                .data
                .behaviours
                .iter()
                .map(|b| b.rules.len())
                .sum::<usize>()
        {
            let slots: usize = self.data.behaviours.iter().map(|b| b.rules.len()).sum();
            self.timers_fired.resize(slots, false);
        }
        let mut slot = 0usize;
        for behaviour in &self.data.behaviours {
            for rule in &behaviour.rules {
                let target = slot;
                slot += 1;
                if let BehaviourTrigger::OnTimer { seconds } = &rule.trigger {
                    if !self.timers_fired[target]
                        && now >= (*seconds * 60.0).round().max(1.0) as u64
                    {
                        self.timers_fired[target] = true;
                        due.push((behaviour.owner, rule.action.clone()));
                    }
                }
            }
        }
        for (owner, action) in due {
            self.apply_action(owner, &action, None, None);
        }
    }

    fn update_tweens(&mut self) {
        let mut index = 0usize;
        while index < self.tweens.len() {
            let mut tween = self.tweens[index].clone();
            tween.elapsed = tween.elapsed.saturating_add(1);
            let t = (tween.elapsed as f32 / tween.total.max(1) as f32).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            let x = tween.from_x + (tween.to_x - tween.from_x) * smooth;
            let y = tween.from_y + (tween.to_y - tween.from_y) * smooth;
            self.sim.set_entity_position(tween.entity, x, y);
            if tween.elapsed >= tween.total.max(1) {
                self.tweens.swap_remove(index);
            } else {
                self.tweens[index] = tween;
                index += 1;
            }
        }
    }

    fn next_random(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 40) as f32) / ((1u64 << 24) as f32)
    }

    fn set_numeric_variable(&mut self, variable: Id, value: f32) {
        if let Some(index) = self.variable_ids.iter().position(|id| *id == variable) {
            if let Some(VariableValue::Number(slot)) = self.variables.get_mut(index) {
                if slot.to_bits() != value.to_bits() {
                    *slot = value;
                    if self.pending_triggers.len() < 256 {
                        self.pending_triggers
                            .push_back(BehaviourTrigger::OnVariableChanged { variable });
                    }
                }
            }
        }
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
                    self.last_sound_kind = 0;
                    self.last_sound_volume = volume.clamp(0.0, 1.0);
                    self.last_sound_pan = 0.0;
                    self.last_sound_crossfade = 0.0;
                }
            }
            BehaviourAction::StopSound { clip } => {
                self.stop_serial = self.stop_serial.wrapping_add(1);
                self.last_stop = clip.clone();
            }
            BehaviourAction::PlayMusic { clip, crossfade } => {
                self.sound_serial = self.sound_serial.wrapping_add(1);
                self.last_sound = clip.clone();
                self.last_sound_kind = 1;
                self.last_sound_volume = 1.0;
                self.last_sound_pan = 0.0;
                self.last_sound_crossfade = crossfade.clamp(0.0, 5.0);
            }
            BehaviourAction::ChangeVariable {
                variable,
                op,
                value,
                value_max,
            } => {
                let Some(index) = self.variable_ids.iter().position(|id| id == variable) else {
                    return;
                };
                let Some(VariableValue::Number(current)) = self.variables.get(index).cloned()
                else {
                    return;
                };
                let next = match op {
                    VariableOp::Set => *value,
                    VariableOp::Add => current + *value,
                    VariableOp::Sub => current - *value,
                    VariableOp::Mul => current * *value,
                    VariableOp::Div => {
                        if value.abs() < 1e-9 {
                            return;
                        }
                        current / *value
                    }
                    VariableOp::Random => {
                        let max = value_max.unwrap_or(*value);
                        let low = value.min(max);
                        let high = value.max(max);
                        low + (high - low) * self.next_random()
                    }
                };
                if next.is_finite() {
                    self.set_numeric_variable(*variable, next);
                }
            }
            BehaviourAction::Wait { .. } => {}
            BehaviourAction::TweenTo { x, y, duration } => {
                let Some(id) = owner.or(event_entity).or(self.player_id) else {
                    return;
                };
                let Some(entity) = self
                    .sim
                    .entities()
                    .iter()
                    .find(|item| item.id == id)
                    .copied()
                else {
                    return;
                };
                let total = (*duration * 60.0).round().max(1.0) as u32;
                if *duration <= 0.0 {
                    self.sim.set_entity_position(id, *x, *y);
                } else {
                    self.tweens.push(TweenRuntime {
                        entity: id,
                        from_x: entity.x,
                        from_y: entity.y,
                        to_x: *x,
                        to_y: *y,
                        elapsed: 0,
                        total,
                    });
                }
            }
            BehaviourAction::Spawn {
                entity,
                x,
                y,
                spread,
            } => {
                let Some(baked) = self
                    .data
                    .scenes
                    .get(self.active_scene)
                    .and_then(|scene| scene.entities.iter().find(|item| item.id == *entity))
                    .cloned()
                else {
                    return;
                };
                let body = baked.components.iter().find_map(|component| {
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
                let motor = baked.components.iter().find_map(|component| {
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
                            wall_jump_power: motor.wall_jump_power,
                            wall_slide_speed: motor.wall_slide_speed,
                            dash_speed: motor.dash_speed,
                            dash_ticks: motor.dash_ticks,
                            dash_cooldown: motor.dash_cooldown,
                        })
                    } else {
                        None
                    }
                });
                let jitter_x = if *spread > 0.0 {
                    (self.next_random() * 2.0 - 1.0) * *spread
                } else {
                    0.0
                };
                let jitter_y = if *spread > 0.0 {
                    (self.next_random() * 2.0 - 1.0) * *spread * 0.5
                } else {
                    0.0
                };
                self.collected.retain(|id| id != entity);
                self.destroyed.retain(|id| id != entity);
                self.sim
                    .respawn_entity(*entity, x + jitter_x, y + jitter_y, body, motor);
            }
            BehaviourAction::BroadcastEvent { name } => {
                if self.pending_triggers.len() < 256 {
                    self.pending_triggers
                        .push_back(BehaviourTrigger::OnEvent { name: name.clone() });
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
            BehaviourAction::CameraShake { strength, duration } => {
                self.camera.trauma = self.camera.trauma.max(strength.clamp(0.0, 1.0));
                if *duration > 0.0 {
                    self.camera.shake_decay_override =
                        Some((self.camera.trauma / duration.max(0.05)).max(0.01));
                }
            }
            BehaviourAction::CameraPan { x, y, duration } => {
                let view_w = CAMERA_VIEW_WIDTH / self.camera.zoom.max(0.01);
                let view_h = CAMERA_VIEW_HEIGHT / self.camera.zoom.max(0.01);
                let total = (*duration * 60.0).round().max(1.0) as u32;
                self.camera.pan = Some(PanRuntime {
                    from_x: self.camera.x,
                    from_y: self.camera.y,
                    to_x: *x - view_w * 0.5,
                    to_y: *y - view_h * 0.5,
                    elapsed: 0,
                    total,
                });
            }
            BehaviourAction::CameraZoom { zoom, duration } => {
                let target = zoom.clamp(0.25, 4.0);
                if *duration > 0.0 {
                    let total = (*duration * 60.0).round().max(1.0) as u32;
                    self.camera.zoom_tween = Some(ZoomTween {
                        from: self.camera.zoom,
                        to: target,
                        elapsed: 0,
                        total,
                    });
                    self.camera.zoom_override = Some(target);
                } else {
                    self.camera.zoom_tween = None;
                    self.camera.zoom_override = Some(target);
                }
            }
            BehaviourAction::CameraFollow { target } => {
                if let Some(resolved) = self.resolve_follow_target(target) {
                    self.camera.follow_override = resolved;
                }
            }
            BehaviourAction::ChasePlayer { speed } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                let Some(player) = self.player_id else {
                    return;
                };
                let (Some((ex, ey, ew, eh)), Some((px, py, pw, ph))) =
                    (self.sim.entity_bounds(id), self.sim.entity_bounds(player))
                else {
                    return;
                };
                let dx = (px + pw * 0.5) - (ex + ew * 0.5);
                let dy = (py + ph * 0.5) - (ey + eh * 0.5);
                let len = (dx * dx + dy * dy).sqrt();
                if len > 1e-4 {
                    let s = speed.max(0.0);
                    self.sim.set_velocity_xy(id, dx / len * s, dy / len * s);
                }
            }
            BehaviourAction::Wander { speed } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                const DIRS: [(f32, f32); 8] = [
                    (1.0, 0.0),
                    (0.707_106_77, 0.707_106_77),
                    (0.0, 1.0),
                    (-0.707_106_77, 0.707_106_77),
                    (-1.0, 0.0),
                    (-0.707_106_77, -0.707_106_77),
                    (0.0, -1.0),
                    (0.707_106_77, -0.707_106_77),
                ];
                let phase = ((self.tick_count() / 45) as usize + id.raw() as usize) % DIRS.len();
                let (dx, dy) = DIRS[phase];
                let s = speed.max(0.0);
                self.sim.set_velocity_xy(id, dx * s, dy * s);
            }
            BehaviourAction::ShootAtPlayer { entity, speed } => {
                let Some(shooter) = owner.or(event_entity) else {
                    return;
                };
                let Some(player) = self.player_id else {
                    return;
                };
                let Some(baked) = self
                    .data
                    .scenes
                    .get(self.active_scene)
                    .and_then(|scene| scene.entities.iter().find(|item| item.id == *entity))
                    .cloned()
                else {
                    return;
                };
                let (Some((sx, sy, sw, sh)), Some((px, py, pw, ph))) = (
                    self.sim.entity_bounds(shooter),
                    self.sim.entity_bounds(player),
                ) else {
                    return;
                };
                let dx = (px + pw * 0.5) - (sx + sw * 0.5);
                let dy = (py + ph * 0.5) - (sy + sh * 0.5);
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-4 {
                    return;
                }
                let body = baked.components.iter().find_map(|component| {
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
                let start_x = sx + sw * 0.5 - body.map_or(16.0, |b| b.width * 0.5 + b.offset_x);
                let start_y = sy + sh * 0.5 - body.map_or(16.0, |b| b.height * 0.5 + b.offset_y);
                self.collected.retain(|id| id != entity);
                self.destroyed.retain(|id| id != entity);
                self.sim
                    .respawn_entity(*entity, start_x, start_y, body, None);
                let s = speed.max(0.0);
                self.sim
                    .set_velocity_xy(*entity, dx / len * s, dy / len * s);
            }
            BehaviourAction::ChangeSceneIf {
                scene,
                variable,
                at_least,
                consume,
            } => {
                let Some(index) = self.variable_ids.iter().position(|id| id == variable) else {
                    return;
                };
                let Some(VariableValue::Number(current)) = self.variables.get(index).cloned()
                else {
                    return;
                };
                if current + 1e-6 >= *at_least {
                    if *consume {
                        let next = (current - *at_least).max(0.0);
                        self.set_numeric_variable(*variable, next);
                    }
                    self.changed_scene = Some(*scene);
                    if let Some(scene_index) =
                        self.data.scenes.iter().position(|item| item.id == *scene)
                    {
                        self.pending_scene = Some(scene_index);
                    }
                } else if self.pending_triggers.len() < 256 {
                    self.pending_triggers.push_back(BehaviourTrigger::OnEvent {
                        name: "doorLocked".to_string(),
                    });
                }
            }
            BehaviourAction::Burst {
                preset,
                count,
                speed,
                lifetime,
            } => {
                let Some(id) = owner.or(event_entity).or(self.player_id) else {
                    return;
                };
                if let Some((x, y, w, h)) = self.sim.entity_bounds(id) {
                    self.burst_at(
                        *preset,
                        x + w * 0.5,
                        y + h * 0.5,
                        *count,
                        *speed,
                        *lifetime,
                        360.0,
                    );
                }
            }
            BehaviourAction::HitStop { ticks } => {
                self.hit_stop_ticks = self.hit_stop_ticks.max((*ticks).min(60));
            }
            BehaviourAction::Flash {
                color,
                duration_ticks,
            } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                if self.fx_index(id).is_none() {
                    return;
                }
                let rgb = hex_rgb(color);
                let total = (*duration_ticks).max(1);
                if self.flash_limiter {
                    // Photosensitivity guard: at most ~2 flashes per second per
                    // entity and dimmer pulse (visual FX only, never simulation).
                    let now = self.tick_count();
                    if let Some(&(_, last)) = self.flash_recent.iter().find(|(e, _)| *e == id) {
                        if now.saturating_sub(last) < 30 {
                            return;
                        }
                    }
                    self.flash_recent.retain(|(e, _)| *e != id);
                    self.flash_recent.push((id, now));
                }
                self.flash_runtime.retain(|flash| flash.entity != id);
                self.flash_runtime.push(FlashRuntime {
                    entity: id,
                    color: rgb,
                    remaining: total,
                    total,
                });
            }
            BehaviourAction::Squash {
                amount,
                duration_ticks,
            } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                let Some((base_x, base_y)) = self.sim.entity_scale(id) else {
                    return;
                };
                self.squash_runtime.retain(|squash| squash.entity != id);
                self.squash_runtime.push(SquashRuntime {
                    entity: id,
                    base_x,
                    base_y,
                    amount: amount.clamp(0.05, 0.8),
                    elapsed: 0,
                    total: (*duration_ticks).max(2),
                });
            }
            BehaviourAction::TweenScale {
                scale_x,
                scale_y,
                duration,
            } => {
                let Some(id) = owner.or(event_entity) else {
                    return;
                };
                let Some((from_x, from_y)) = self.sim.entity_scale(id) else {
                    return;
                };
                let total = (*duration * 60.0).round().max(1.0) as u32;
                self.scale_tweens.retain(|tween| tween.entity != id);
                if *duration <= 0.0 {
                    self.sim.set_entity_scale(id, *scale_x, *scale_y);
                } else {
                    self.scale_tweens.push(ScaleTweenRuntime {
                        entity: id,
                        from_x,
                        from_y,
                        to_x: *scale_x,
                        to_y: *scale_y,
                        elapsed: 0,
                        total,
                    });
                }
            }
            BehaviourAction::TweenOpacity { opacity, duration } => {
                let Some(id) = owner.or(event_entity).or(self.player_id) else {
                    return;
                };
                let from = self.fx_values(id).map(|values| values[0]).unwrap_or(1.0);
                let total = (*duration * 60.0).round().max(1.0) as u32;
                self.opacity_tweens.retain(|tween| tween.entity != id);
                if *duration <= 0.0 {
                    if let Some(index) = self.fx_index(id) {
                        self.entity_fx[index * FX_STRIDE] = opacity.clamp(0.0, 1.0);
                    }
                } else {
                    self.opacity_tweens.push(OpacityTweenRuntime {
                        entity: id,
                        from,
                        to: opacity.clamp(0.0, 1.0),
                        elapsed: 0,
                        total,
                    });
                }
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

    pub fn variables_json(&self) -> String {
        let items: Vec<serde_json::Value> = self
            .variables
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let id = self.variable_ids.get(index).copied().unwrap_or(Id(0));
                let name = self
                    .data
                    .variables
                    .get(index)
                    .map(|variable| variable.name.clone())
                    .unwrap_or_default();
                match value {
                    VariableValue::Number(number) => serde_json::json!({
                        "index": index, "id": id.raw(), "name": name, "type": "number",
                        "value": number, "text": if (number.fract()).abs() < 1e-6 { format!("{}", number.round() as i64) } else { format!("{number:.2}") }
                    }),
                    VariableValue::Bool(flag) => serde_json::json!({
                        "index": index, "id": id.raw(), "name": name, "type": "bool",
                        "value": if *flag { 1.0 } else { 0.0 }, "text": flag.to_string()
                    }),
                    VariableValue::Text(text) => serde_json::json!({
                        "index": index, "id": id.raw(), "name": name, "type": "text",
                        "value": 0.0, "text": text
                    }),
                    VariableValue::List(items) => serde_json::json!({
                        "index": index, "id": id.raw(), "name": name, "type": "list",
                        "value": items.first().copied().unwrap_or(0.0), "text": format!("[{items:?}]")
                    }),
                }
            })
            .collect();
        serde_json::json!({ "variables": items }).to_string()
    }

    /// Drains queued script triggers as a JSON array (stage 19 worker bridge).
    /// Zero cost when no behaviour carries a script: the queue stays empty.
    pub fn take_script_events_json(&mut self) -> String {
        let events: Vec<ScriptTriggerEvent> = self.script_events.drain(..).collect();
        serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string())
    }

    /// Applies typed script actions (same `BehaviourAction` schema as cards)
    /// through the deterministic engine. Returns how many were accepted.
    pub fn apply_script_actions(&mut self, actions_json: &str) -> u32 {
        let Ok(items) = serde_json::from_str::<Vec<ScriptActionRequest>>(actions_json) else {
            return 0;
        };
        let mut applied = 0_u32;
        for item in items.into_iter().take(64) {
            let Some((owner, has_script)) = self
                .data
                .behaviours
                .iter()
                .find(|behaviour| behaviour.id == item.behaviour)
                .map(|behaviour| (behaviour.owner, behaviour.script.is_some()))
            else {
                continue;
            };
            if !has_script {
                continue;
            }
            self.apply_action(owner, &item.action, None, None);
            applied += 1;
            if self.rule_depth == 0 {
                while let Some(next) = self.pending_triggers.pop_front() {
                    if self.rule_depth >= 12 {
                        self.pending_triggers.clear();
                        break;
                    }
                    self.rule_depth += 1;
                    self.run_rules(&next, None, None, None);
                    self.rule_depth -= 1;
                }
            }
        }
        applied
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

    pub fn last_sound_kind(&self) -> u32 {
        self.last_sound_kind
    }

    pub fn last_sound_volume(&self) -> f32 {
        self.last_sound_volume
    }

    pub fn last_sound_pan(&self) -> f32 {
        self.last_sound_pan
    }

    pub fn last_sound_crossfade(&self) -> f32 {
        self.last_sound_crossfade
    }

    pub fn sound_stop_serial(&self) -> u32 {
        self.stop_serial
    }

    pub fn last_stop(&self) -> &str {
        &self.last_stop
    }

    pub fn last_stop_ptr(&self) -> *const u8 {
        self.last_stop.as_ptr()
    }

    pub fn last_stop_len(&self) -> usize {
        self.last_stop.len()
    }

    pub fn sound_emitter_count(&self) -> usize {
        self.emitters.len()
    }

    pub fn sound_emitter_id(&self, index: usize) -> Option<Id> {
        self.emitters.get(index).map(|emitter| emitter.id)
    }

    pub fn sound_emitter_clip(&self, index: usize) -> Option<&str> {
        self.emitters
            .get(index)
            .map(|emitter| emitter.clip.as_str())
    }

    pub fn sound_emitter_clip_ptr(&self, index: usize) -> *const u8 {
        self.emitters
            .get(index)
            .map(|emitter| emitter.clip.as_ptr())
            .unwrap_or(std::ptr::null())
    }

    pub fn sound_emitter_clip_len(&self, index: usize) -> usize {
        self.emitters
            .get(index)
            .map(|emitter| emitter.clip.len())
            .unwrap_or(0)
    }

    pub fn sound_emitter_volume(&self, index: usize) -> f32 {
        self.emitters
            .get(index)
            .map(|emitter| emitter.out_volume)
            .unwrap_or(0.0)
    }

    pub fn sound_emitter_pan(&self, index: usize) -> f32 {
        self.emitters
            .get(index)
            .map(|emitter| emitter.pan)
            .unwrap_or(0.0)
    }

    pub fn sound_emitter_looping(&self, index: usize) -> bool {
        self.emitters
            .get(index)
            .map(|emitter| emitter.looping)
            .unwrap_or(false)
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

    fn story_numeric(&self, variable: Id) -> f32 {
        let Some(index) = self.variable_ids.iter().position(|id| *id == variable) else {
            return 0.0;
        };
        match self.variables.get(index) {
            Some(VariableValue::Number(value)) => *value,
            _ => 0.0,
        }
    }

    fn add_story_numeric(&mut self, variable: Id, delta: f32) {
        let current = self.story_numeric(variable);
        let next = current + delta;
        if next.is_finite() {
            self.set_numeric_variable(variable, next);
        }
    }

    fn give_story_item(&mut self, item_id: Id, count: u32) {
        let Some(index) = self.data.items.iter().position(|item| item.id == item_id) else {
            return;
        };
        let max = self
            .data
            .items
            .get(index)
            .map(|item| item.stack_max)
            .unwrap_or(1)
            .max(1);
        if let Some(slot) = self.story_inventory.get_mut(index) {
            *slot = slot.saturating_add(count).min(max);
        }
    }

    fn complete_quest(&mut self, index: usize) {
        if self.story_quest_done.get(index).copied().unwrap_or(true) {
            return;
        }
        if let Some(slot) = self.story_quest_done.get_mut(index) {
            *slot = true;
        }
        if let Some(slot) = self.story_quest_active.get_mut(index) {
            *slot = false;
        }
        let Some(quest) = self.data.quests.get(index).cloned() else {
            return;
        };
        self.add_story_numeric(quest.reward_variable, quest.reward_amount);
        if let Some(item) = quest.reward_item {
            self.give_story_item(item, quest.reward_item_count);
        }
    }

    fn apply_story_effect(&mut self, effect: &DialogueEffect) {
        match effect {
            DialogueEffect::AddVariable { variable, amount } => {
                self.add_story_numeric(*variable, *amount);
            }
            DialogueEffect::SetVariable { variable, value } => {
                self.set_numeric_variable(*variable, *value);
            }
            DialogueEffect::GiveItem { item, count } => {
                self.give_story_item(*item, *count);
            }
            DialogueEffect::StartQuest { quest } => {
                if let Some(index) = self.data.quests.iter().position(|item| item.id == *quest) {
                    if !self.story_quest_done.get(index).copied().unwrap_or(false) {
                        if let Some(slot) = self.story_quest_active.get_mut(index) {
                            *slot = true;
                        }
                    }
                }
            }
            DialogueEffect::CompleteQuest { quest } => {
                if let Some(index) = self.data.quests.iter().position(|item| item.id == *quest) {
                    self.complete_quest(index);
                }
            }
        }
    }

    fn dialogue_condition_met(&self, condition: &DialogueCondition) -> bool {
        match condition {
            DialogueCondition::VariableAtLeast { variable, at_least } => {
                self.story_numeric(*variable) + 1e-4 >= *at_least
            }
            DialogueCondition::HasItem { item, count } => {
                self.data
                    .items
                    .iter()
                    .position(|entry| entry.id == *item)
                    .and_then(|index| self.story_inventory.get(index).copied())
                    .unwrap_or(0)
                    >= *count
            }
        }
    }

    fn update_quests(&mut self) {
        let mut completed = Vec::new();
        for (index, quest) in self.data.quests.iter().enumerate() {
            if self.story_quest_done.get(index).copied().unwrap_or(false)
                || !self.story_quest_active.get(index).copied().unwrap_or(false)
            {
                continue;
            }
            if quest
                .steps
                .iter()
                .all(|step| self.story_numeric(step.variable) + 1e-4 >= step.target)
            {
                completed.push(index);
            }
        }
        for index in completed {
            self.complete_quest(index);
        }
    }

    fn update_story_facing(&mut self) {
        let mask = self.input_mask;
        let mut fx = 0.0_f32;
        let mut fy = 0.0_f32;
        if mask & ACTION_LEFT != 0 {
            fx -= 1.0;
        }
        if mask & ACTION_RIGHT != 0 {
            fx += 1.0;
        }
        if mask & ACTION_UP != 0 {
            fy -= 1.0;
        }
        if mask & ACTION_DOWN != 0 {
            fy += 1.0;
        }
        if fx == 0.0 && fy == 0.0 {
            if let Some(player) = self
                .player_id
                .and_then(|id| self.sim.entities().iter().find(|entity| entity.id == id))
            {
                if player.vx.abs() + player.vy.abs() > 8.0 {
                    fx = player.vx;
                    fy = player.vy;
                }
            }
        }
        let length = (fx * fx + fy * fy).sqrt();
        if length > 0.001 {
            self.story_facing = (fx / length, fy / length);
        }
    }

    fn update_interaction_prompt(&mut self) {
        self.story_prompt_npc = None;
        if self.story_dialogue.is_some() {
            return;
        }
        let Some(player_id) = self.player_id else {
            return;
        };
        let Some((px, py, pw, ph)) = self.sim.entity_bounds(player_id) else {
            return;
        };
        let pcx = px + pw * 0.5;
        let pcy = py + ph * 0.5;
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            return;
        };
        let facing = self.story_facing;
        let mut best: Option<(f32, Id)> = None;
        for entity in &scene.entities {
            let Some(Component::Npc(npc)) = entity
                .components
                .iter()
                .find(|component| matches!(component, Component::Npc(_)))
            else {
                continue;
            };
            let center = self
                .sim
                .entity_bounds(entity.id)
                .map(|(x, y, w, h)| (x + w * 0.5, y + h * 0.5))
                .or_else(|| {
                    entity.components.iter().find_map(|component| {
                        if let Component::Transform(transform) = component {
                            Some((transform.x + 16.0, transform.y + 16.0))
                        } else {
                            None
                        }
                    })
                });
            let Some((ncx, ncy)) = center else {
                continue;
            };
            let dx = ncx - pcx;
            let dy = ncy - pcy;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > npc.range.max(8.0) {
                continue;
            }
            let dot = if distance > 0.001 {
                (dx * facing.0 + dy * facing.1) / distance
            } else {
                1.0
            };
            if dot < 0.35 {
                continue;
            }
            if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                best = Some((distance, entity.id));
            }
        }
        self.story_prompt_npc = best.map(|(_, id)| id);
    }

    /// Opens the facing NPC's dialogue (stage 27). Returns 1 when dialogue opens.
    pub fn interact(&mut self) -> u32 {
        if self.story_dialogue.is_some() {
            return 0;
        }
        let Some(npc_id) = self.story_prompt_npc else {
            return 0;
        };
        let Some(scene) = self.data.scenes.get(self.active_scene) else {
            return 0;
        };
        let Some(entity) = scene.entities.iter().find(|entity| entity.id == npc_id) else {
            return 0;
        };
        let Some(Component::Npc(npc)) = entity
            .components
            .iter()
            .find(|component| matches!(component, Component::Npc(_)))
        else {
            return 0;
        };
        let Some(dialogue_index) = self
            .data
            .dialogues
            .iter()
            .position(|dialogue| dialogue.id == npc.dialogue)
        else {
            return 0;
        };
        let Some(start) = self.data.dialogues[dialogue_index].start else {
            return 0;
        };
        let Some(node_index) = self.data.dialogues[dialogue_index]
            .nodes
            .iter()
            .position(|node| node.id == start)
        else {
            return 0;
        };
        self.story_dialogue = Some((dialogue_index, node_index));
        self.story_prompt_npc = None;
        1
    }

    /// Advances a non-choice dialogue node. Returns 1 moved, 2 closed, 0 blocked.
    pub fn dialogue_advance(&mut self) -> u32 {
        let Some((dialogue_index, node_index)) = self.story_dialogue else {
            return 0;
        };
        let Some(dialogue) = self.data.dialogues.get(dialogue_index) else {
            self.story_dialogue = None;
            return 2;
        };
        let Some(node) = dialogue.nodes.get(node_index) else {
            self.story_dialogue = None;
            return 2;
        };
        if !node.choices.is_empty() {
            return 0;
        }
        if let Some(next) = node.next {
            if let Some(next_index) = dialogue.nodes.iter().position(|item| item.id == next) {
                self.story_dialogue = Some((dialogue_index, next_index));
                return 1;
            }
        }
        self.story_dialogue = None;
        self.update_interaction_prompt();
        2
    }

    /// Chooses a visible dialogue choice by original index. Returns 1 on success.
    pub fn dialogue_choose(&mut self, choice_index: u32) -> u32 {
        let Some((dialogue_index, node_index)) = self.story_dialogue else {
            return 0;
        };
        let Some(choice) = self
            .data
            .dialogues
            .get(dialogue_index)
            .and_then(|dialogue| dialogue.nodes.get(node_index))
            .and_then(|node| node.choices.get(choice_index as usize))
            .cloned()
        else {
            return 0;
        };
        if let Some(condition) = &choice.condition {
            if !self.dialogue_condition_met(condition) {
                return 0;
            }
        }
        for effect in &choice.effects {
            self.apply_story_effect(effect);
        }
        if let Some(next) = choice.next {
            let next_index = self.data.dialogues[dialogue_index]
                .nodes
                .iter()
                .position(|node| node.id == next);
            if let Some(next_index) = next_index {
                self.story_dialogue = Some((dialogue_index, next_index));
            } else {
                self.story_dialogue = None;
            }
        } else {
            self.story_dialogue = None;
        }
        self.update_quests();
        self.update_interaction_prompt();
        1
    }

    /// Closes the active dialogue. Returns 1 when a dialogue was active.
    pub fn dialogue_close(&mut self) -> u32 {
        if self.story_dialogue.take().is_none() {
            return 0;
        }
        self.update_interaction_prompt();
        1
    }

    /// Uses a consumable item stack: consumes one and applies its use variable.
    pub fn item_use(&mut self, index: u32) -> u32 {
        let Some(item) = self.data.items.get(index as usize).cloned() else {
            return 0;
        };
        if item.kind != pixia_ir::ItemKind::Consumable {
            return 0;
        }
        if self
            .story_inventory
            .get(index as usize)
            .copied()
            .unwrap_or(0)
            == 0
        {
            return 0;
        }
        if let Some(slot) = self.story_inventory.get_mut(index as usize) {
            *slot -= 1;
        }
        if let Some(variable) = item.use_variable {
            self.add_story_numeric(variable, item.use_amount);
        }
        self.update_quests();
        1
    }

    /// Toggles an equip item (only one equipped item at a time).
    pub fn item_equip(&mut self, index: u32) -> u32 {
        let Some(item) = self.data.items.get(index as usize).cloned() else {
            return 0;
        };
        if item.kind != pixia_ir::ItemKind::Equip {
            return 0;
        }
        if self
            .story_inventory
            .get(index as usize)
            .copied()
            .unwrap_or(0)
            == 0
        {
            return 0;
        }
        let currently = self
            .story_equipped
            .get(index as usize)
            .copied()
            .unwrap_or(false);
        self.story_equipped.fill(false);
        if let Some(slot) = self.story_equipped.get_mut(index as usize) {
            *slot = !currently;
        }
        1
    }

    /// Live story presentation payload for the preview/export overlays.
    pub fn story_state_json(&self) -> String {
        let dialogue = self
            .story_dialogue
            .and_then(|(dialogue_index, node_index)| {
                let dialogue = self.data.dialogues.get(dialogue_index)?;
                let node = dialogue.nodes.get(node_index)?;
                let choices: Vec<serde_json::Value> = node
                    .choices
                    .iter()
                    .enumerate()
                    .filter(|(_, choice)| {
                        choice
                            .condition
                            .as_ref()
                            .is_none_or(|condition| self.dialogue_condition_met(condition))
                    })
                    .map(|(index, choice)| {
                        serde_json::json!({
                            "index": index,
                            "id": choice.id.raw(),
                            "textFa": choice.text_fa,
                            "textEn": choice.text_en,
                        })
                    })
                    .collect();
                Some(serde_json::json!({
                    "dialogueId": dialogue.id.raw(),
                    "dialogueName": dialogue.name,
                    "nodeId": node.id.raw(),
                    "speaker": node.speaker,
                    "textFa": node.text_fa,
                    "textEn": node.text_en,
                    "choices": choices,
                    "hasNext": node.next.is_some(),
                }))
            })
            .unwrap_or(serde_json::Value::Null);
        let prompt = self
            .story_prompt_npc
            .and_then(|npc_id| {
                let scene = self.data.scenes.get(self.active_scene)?;
                let entity = scene.entities.iter().find(|entity| entity.id == npc_id)?;
                let npc = entity.components.iter().find_map(|component| {
                    if let Component::Npc(npc) = component {
                        Some(npc)
                    } else {
                        None
                    }
                })?;
                Some(serde_json::json!({
                    "npcId": npc_id.raw(),
                    "promptFa": npc.prompt_fa,
                    "promptEn": npc.prompt_en,
                }))
            })
            .unwrap_or(serde_json::Value::Null);
        let quests: Vec<serde_json::Value> = self
            .data
            .quests
            .iter()
            .enumerate()
            .map(|(index, quest)| {
                let done = self.story_quest_done.get(index).copied().unwrap_or(false);
                let active = self.story_quest_active.get(index).copied().unwrap_or(false);
                let state = if done {
                    "done"
                } else if active {
                    "active"
                } else {
                    "inactive"
                };
                let steps: Vec<serde_json::Value> = quest
                    .steps
                    .iter()
                    .map(|step| {
                        let current = self.story_numeric(step.variable);
                        serde_json::json!({
                            "textFa": step.text_fa,
                            "textEn": step.text_en,
                            "current": current,
                            "target": step.target,
                            "done": current + 1e-4 >= step.target,
                        })
                    })
                    .collect();
                serde_json::json!({
                    "index": index,
                    "id": quest.id.raw(),
                    "nameFa": quest.name_fa,
                    "nameEn": quest.name_en,
                    "state": state,
                    "steps": steps,
                })
            })
            .collect();
        let inventory: Vec<serde_json::Value> = self
            .data
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let count = self.story_inventory.get(index).copied().unwrap_or(0);
                let equipped = self.story_equipped.get(index).copied().unwrap_or(false);
                serde_json::json!({
                    "index": index,
                    "itemId": item.id.raw(),
                    "nameFa": item.name_fa,
                    "nameEn": item.name_en,
                    "descriptionFa": item.description_fa,
                    "descriptionEn": item.description_en,
                    "kind": item.kind.as_str(),
                    "count": count,
                    "stackMax": item.stack_max,
                    "equipped": equipped,
                    "usable": item.kind == pixia_ir::ItemKind::Consumable && count > 0,
                    "equippable": item.kind == pixia_ir::ItemKind::Equip && count > 0,
                })
            })
            .collect();
        let active_quests = self
            .story_quest_active
            .iter()
            .filter(|active| **active)
            .count();
        serde_json::json!({
            "dialogue": dialogue,
            "prompt": prompt,
            "quests": quests,
            "inventory": inventory,
            "activeQuests": active_quests,
            "ownedItems": self.story_inventory.iter().filter(|count| **count > 0).count(),
        })
        .to_string()
    }

    /// Exports quest/inventory/variable state for the stage 28 save system.
    pub fn export_story_state(&self) -> String {
        let state = StorySaveState {
            variables: self.variables.clone(),
            quest_active: self.story_quest_active.clone(),
            quest_done: self.story_quest_done.clone(),
            inventory: self.story_inventory.clone(),
            equipped: self.story_equipped.clone(),
        };
        serde_json::to_string(&state).unwrap_or_else(|_| "{}".to_string())
    }

    /// Restores a previously exported story state (stage 28 contract).
    pub fn import_story_state(&mut self, json: &str) -> bool {
        let Ok(state) = serde_json::from_str::<StorySaveState>(json) else {
            return false;
        };
        for (index, value) in state.variables.into_iter().enumerate() {
            if let Some(slot) = self.variables.get_mut(index) {
                *slot = value;
            }
        }
        let quest_slots = self.data.quests.len();
        self.story_quest_active = (0..quest_slots)
            .map(|index| state.quest_active.get(index).copied().unwrap_or(false))
            .collect();
        self.story_quest_done = (0..quest_slots)
            .map(|index| state.quest_done.get(index).copied().unwrap_or(false))
            .collect();
        let item_slots = self.data.items.len();
        self.story_inventory = (0..item_slots)
            .map(|index| {
                let max = self
                    .data
                    .items
                    .get(index)
                    .map(|item| item.stack_max)
                    .unwrap_or(1)
                    .max(1);
                state.inventory.get(index).copied().unwrap_or(0).min(max)
            })
            .collect();
        self.story_equipped = (0..item_slots)
            .map(|index| state.equipped.get(index).copied().unwrap_or(false))
            .collect();
        self.update_quests();
        self.update_interaction_prompt();
        true
    }

    /// Current checkpoint touch serial; shell autosaves when it changes.
    pub fn checkpoint_serial(&self) -> u32 {
        self.checkpoint_serial
    }

    /// Switches to a scene by id (level map / level select). Returns 1 on ok.
    pub fn start_scene(&mut self, scene_id: Id) -> u32 {
        let Some(index) = self
            .data
            .scenes
            .iter()
            .position(|scene| scene.id == scene_id)
        else {
            return 0;
        };
        self.switch_scene(index);
        1
    }

    /// Persistent variable profile for cross-run progress (stage 28).
    pub fn persistent_variables_json(&self) -> String {
        let variables: Vec<SavedVariable> = self
            .data
            .variables
            .iter()
            .enumerate()
            .filter(|(_, variable)| variable.persistent)
            .map(|(index, variable)| SavedVariable {
                index: index as u32,
                name: variable.name.clone(),
                persistent: true,
                value: self
                    .variables
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| variable.value.clone()),
            })
            .collect();
        serde_json::to_string(&PersistentVarsFile { variables })
            .unwrap_or_else(|_| "{\"variables\":[]}".to_string())
    }

    /// Applies a persistent variable profile; only flagged variables change.
    pub fn load_persistent_variables(&mut self, json: &str) -> u32 {
        let Ok(file) = serde_json::from_str::<PersistentVarsFile>(json) else {
            return 0;
        };
        let mut applied = 0_u32;
        for saved in file.variables {
            let Some(index) = self
                .data
                .variables
                .iter()
                .position(|variable| variable.persistent && variable.name == saved.name)
            else {
                continue;
            };
            let compatible = matches!(
                (self.variables.get(index), &saved.value),
                (Some(VariableValue::Number(_)), VariableValue::Number(_))
                    | (Some(VariableValue::Bool(_)), VariableValue::Bool(_))
                    | (Some(VariableValue::Text(_)), VariableValue::Text(_))
                    | (Some(VariableValue::List(_)), VariableValue::List(_))
            );
            if !compatible {
                continue;
            }
            if let VariableValue::Number(number) = saved.value {
                let variable_id = self.data.variables[index].id;
                self.set_numeric_variable(variable_id, number);
            } else if let Some(slot) = self.variables.get_mut(index) {
                *slot = saved.value;
            }
            applied += 1;
        }
        applied
    }

    /// Exports a versioned full save slot JSON (stage 28).
    pub fn export_save_json(&self, meta_json: &str) -> String {
        let meta: SaveMetadata = serde_json::from_str(meta_json).unwrap_or_default();
        let thumbnail = meta.thumbnail.filter(|value| {
            (value.starts_with("data:image/png;base64,")
                || value.starts_with("data:image/jpeg;base64,"))
                && value.len() <= 512 * 1024
        });
        let scene = self.data.scenes.get(self.active_scene);
        let variables: Vec<SavedVariable> = self
            .data
            .variables
            .iter()
            .enumerate()
            .map(|(index, variable)| SavedVariable {
                index: index as u32,
                name: variable.name.clone(),
                persistent: variable.persistent,
                value: self
                    .variables
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| variable.value.clone()),
            })
            .collect();
        let story = if self.data.persistence.persist_quests_inventory {
            Some(StorySaveState {
                variables: Vec::new(),
                quest_active: self.story_quest_active.clone(),
                quest_done: self.story_quest_done.clone(),
                inventory: self.story_inventory.clone(),
                equipped: self.story_equipped.clone(),
            })
        } else {
            None
        };
        let persist_scene = self.data.persistence.persist_scene_state;
        let file = GameSaveFile {
            save_version: GAME_SAVE_VERSION,
            slot: meta.slot,
            timestamp_ms: meta.timestamp_ms,
            scene_index: self.active_scene as u32,
            scene_id: scene.map(|scene| scene.id.raw()).unwrap_or(0),
            scene_name: scene.map(|scene| scene.name.clone()).unwrap_or_default(),
            thumbnail,
            checkpoint: meta.checkpoint,
            variables,
            story,
            sim: persist_scene.then(|| self.sim.save_state()),
            health: if persist_scene {
                self.health
                    .iter()
                    .map(|(id, hp, max)| SavedHealth {
                        id: id.raw(),
                        hp: *hp,
                        max: *max,
                    })
                    .collect()
            } else {
                Vec::new()
            },
            collected: if persist_scene {
                self.collected.iter().map(|id| id.raw()).collect()
            } else {
                Vec::new()
            },
            destroyed: if persist_scene {
                self.destroyed.iter().map(|id| id.raw()).collect()
            } else {
                Vec::new()
            },
            engine_rng_state: self.rng_state,
            fx_rng: self.fx_rng,
            checkpoint_serial: self.checkpoint_serial,
            input_mask: self.input_mask,
            prev_input_mask: self.prev_input_mask,
            damage_cooldown: self.damage_cooldown,
            story_facing_x: self.story_facing.0,
            story_facing_y: self.story_facing.1,
            ai: self
                .ai_agents
                .iter()
                .map(|agent| SavedAiAgent {
                    entity: agent.entity.raw(),
                    waypoint_index: agent.waypoint_index,
                    waypoint_forward: agent.waypoint_forward,
                    direction: agent.direction,
                    cached_vx: agent.cached_vx,
                    cached_vy: agent.cached_vy,
                    next_attack_tick: agent.next_attack_tick,
                    leap_until_tick: agent.leap_until_tick,
                    seen: agent.seen,
                })
                .collect(),
            patrol_directions: self
                .patrol_directions
                .iter()
                .map(|(id, direction)| (id.raw(), *direction))
                .collect(),
        };
        serde_json::to_string(&file).unwrap_or_else(|_| "{}".to_string())
    }

    fn migrate_legacy_save(&self, value: &serde_json::Value) -> Option<GameSaveFile> {
        let legacy: LegacySaveV1 = serde_json::from_value(value.clone()).ok()?;
        let variables: Vec<SavedVariable> = legacy
            .variables
            .into_iter()
            .enumerate()
            .map(|(index, value)| SavedVariable {
                index: index as u32,
                name: self
                    .data
                    .variables
                    .get(index)
                    .map(|variable| variable.name.clone())
                    .unwrap_or_default(),
                persistent: self
                    .data
                    .variables
                    .get(index)
                    .map(|variable| variable.persistent)
                    .unwrap_or(false),
                value,
            })
            .collect();
        let scene = self.data.scenes.get(self.active_scene);
        Some(GameSaveFile {
            save_version: GAME_SAVE_VERSION,
            slot: 0,
            timestamp_ms: 0,
            scene_index: self.active_scene as u32,
            scene_id: scene.map(|scene| scene.id.raw()).unwrap_or(0),
            scene_name: scene.map(|scene| scene.name.clone()).unwrap_or_default(),
            thumbnail: None,
            checkpoint: false,
            variables,
            story: Some(StorySaveState {
                variables: Vec::new(),
                quest_active: legacy.quest_active,
                quest_done: legacy.quest_done,
                inventory: legacy.inventory,
                equipped: legacy.equipped,
            }),
            sim: None,
            health: Vec::new(),
            collected: Vec::new(),
            destroyed: Vec::new(),
            engine_rng_state: self.rng_state,
            fx_rng: self.fx_rng,
            checkpoint_serial: self.checkpoint_serial,
            input_mask: self.input_mask,
            prev_input_mask: self.prev_input_mask,
            damage_cooldown: self.damage_cooldown,
            story_facing_x: self.story_facing.0,
            story_facing_y: self.story_facing.1,
            ai: Vec::new(),
            patrol_directions: Vec::new(),
        })
    }

    /// Imports a save slot JSON with version migration (stage 28).
    /// Returns 0 invalid, 1 loaded current version, 2 migrated legacy version.
    pub fn import_save_json(&mut self, json: &str) -> u32 {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
            return 0;
        };
        if !value.is_object() {
            return 0;
        }
        let (file, migrated) = match value.get("saveVersion").and_then(|v| v.as_u64()) {
            Some(version) if version == u64::from(GAME_SAVE_VERSION) => {
                let Ok(file) = serde_json::from_value::<GameSaveFile>(value) else {
                    return 0;
                };
                (file, false)
            }
            Some(1) => {
                let Some(file) = self.migrate_legacy_save(&value) else {
                    return 0;
                };
                (file, true)
            }
            None => {
                let has_legacy_field = [
                    "variables",
                    "questActive",
                    "questDone",
                    "inventory",
                    "equipped",
                ]
                .iter()
                .any(|key| value.get(*key).is_some());
                if !has_legacy_field {
                    return 0;
                }
                let Some(file) = self.migrate_legacy_save(&value) else {
                    return 0;
                };
                (file, true)
            }
            Some(_) => return 0,
        };
        if file.save_version != GAME_SAVE_VERSION {
            return 0;
        }
        if let Some(sim_state) = file.sim.as_ref() {
            if self.data.persistence.persist_scene_state {
                if self.data.scenes.is_empty() {
                    return 0;
                }
                let target = (file.scene_index as usize).min(self.data.scenes.len() - 1);
                if target != self.active_scene {
                    self.switch_scene(target);
                }
                let mut candidate = self.sim.clone();
                if !candidate.restore_state(sim_state) {
                    return 0;
                }
                self.sim = candidate;
                self.health = file
                    .health
                    .iter()
                    .map(|entry| (Id(entry.id), entry.hp, entry.max))
                    .collect();
                self.collected = file.collected.iter().map(|id| Id(*id)).collect();
                self.destroyed = file.destroyed.iter().map(|id| Id(*id)).collect();
                self.rng_state = file.engine_rng_state;
                self.fx_rng = file.fx_rng;
                self.checkpoint_serial = file.checkpoint_serial;
                self.input_mask = file.input_mask & ALL_ACTIONS;
                self.prev_input_mask = file.prev_input_mask & ALL_ACTIONS;
                self.damage_cooldown = file.damage_cooldown;
                self.story_facing = (
                    if file.story_facing_x.is_finite() {
                        file.story_facing_x
                    } else {
                        1.0
                    },
                    if file.story_facing_y.is_finite() {
                        file.story_facing_y
                    } else {
                        0.0
                    },
                );
                if file.ai.len() == self.ai_agents.len() {
                    for (agent, saved) in self.ai_agents.iter_mut().zip(file.ai.iter()) {
                        if agent.entity.raw() != saved.entity {
                            continue;
                        }
                        agent.waypoint_index = saved.waypoint_index;
                        agent.waypoint_forward = saved.waypoint_forward;
                        agent.direction = saved.direction;
                        agent.cached_vx = saved.cached_vx;
                        agent.cached_vy = saved.cached_vy;
                        agent.next_attack_tick = saved.next_attack_tick;
                        agent.leap_until_tick = saved.leap_until_tick;
                        agent.seen = saved.seen;
                    }
                }
                self.patrol_directions = file
                    .patrol_directions
                    .iter()
                    .map(|(id, direction)| (Id(*id), *direction))
                    .collect();
                self.pending_scene = None;
                self.pending_actions.clear();
                self.pending_triggers.clear();
                self.pending_deaths.clear();
                self.changed_scene = None;
                self.goal_reached = false;
                self.paused = false;
                self.hit_stop_ticks = 0;
                self.update_camera();
            }
        }
        for saved in &file.variables {
            let index = saved.index as usize;
            let target = if index < self.variables.len() {
                Some(index)
            } else {
                self.data
                    .variables
                    .iter()
                    .position(|variable| variable.name == saved.name)
            };
            if let Some(index) = target {
                if let Some(slot) = self.variables.get_mut(index) {
                    *slot = saved.value.clone();
                }
            }
        }
        if self.data.persistence.persist_quests_inventory {
            if let Some(story) = &file.story {
                let quest_slots = self.data.quests.len();
                self.story_quest_active = (0..quest_slots)
                    .map(|index| story.quest_active.get(index).copied().unwrap_or(false))
                    .collect();
                self.story_quest_done = (0..quest_slots)
                    .map(|index| story.quest_done.get(index).copied().unwrap_or(false))
                    .collect();
                let item_slots = self.data.items.len();
                self.story_inventory = (0..item_slots)
                    .map(|index| {
                        let max = self
                            .data
                            .items
                            .get(index)
                            .map(|item| item.stack_max)
                            .unwrap_or(1)
                            .max(1);
                        story.inventory.get(index).copied().unwrap_or(0).min(max)
                    })
                    .collect();
                self.story_equipped = (0..item_slots)
                    .map(|index| story.equipped.get(index).copied().unwrap_or(false))
                    .collect();
            }
        }
        self.story_dialogue = None;
        self.update_quests();
        self.update_interaction_prompt();
        if migrated {
            2
        } else {
            1
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.paused
    }

    /// Routes a UI widget action through the Rust engine so scene changes and
    /// pause/win state stay in the deterministic simulation (stage 17).
    /// Returns: 0 none/UI-local, 1 scene changed, 2 restarted, 3 paused,
    /// 4 resumed, 5 win, 6 lose, 7 start game.
    pub fn ui_action(&mut self, widget_id: Id) -> u32 {
        let action = self
            .data
            .ui_screens
            .iter()
            .flat_map(|screen| screen.widgets.iter())
            .find(|widget| widget.id == widget_id)
            .map(|widget| widget.action.clone());
        let Some(action) = action else {
            return 0;
        };
        match action {
            pixia_ir::UiAction::None => 0,
            pixia_ir::UiAction::StartGame => 7,
            pixia_ir::UiAction::Pause => {
                self.paused = true;
                3
            }
            pixia_ir::UiAction::Resume => {
                self.paused = false;
                4
            }
            pixia_ir::UiAction::Restart => {
                let scene = self.active_scene;
                self.switch_scene(scene);
                2
            }
            pixia_ir::UiAction::Win => {
                self.goal_reached = true;
                5
            }
            pixia_ir::UiAction::ChangeScene { scene } => {
                if let Some(index) = self.data.scenes.iter().position(|item| item.id == scene) {
                    self.switch_scene(index);
                    1
                } else {
                    0
                }
            }
            pixia_ir::UiAction::Undo => {
                if self.puzzle_undo() > 0 {
                    1
                } else {
                    0
                }
            }
            pixia_ir::UiAction::NextLevel => {
                if self.data.scenes.is_empty() {
                    return 0;
                }
                let next = (self.active_scene + 1) % self.data.scenes.len();
                self.switch_scene(next);
                1
            }
            pixia_ir::UiAction::StartScene { scene } => {
                if let Some(index) = self.data.scenes.iter().position(|item| item.id == scene) {
                    self.switch_scene(index);
                    7
                } else {
                    0
                }
            }
            pixia_ir::UiAction::OpenScreen { .. }
            | pixia_ir::UiAction::CloseScreen
            | pixia_ir::UiAction::ToggleLanguage
            | pixia_ir::UiAction::VolumeUp
            | pixia_ir::UiAction::VolumeDown => 0,
        }
    }

    /// Deterministic UI binding evaluation for every widget in the project.
    pub fn ui_bindings_json(&self) -> String {
        fn format_number(value: f64) -> String {
            if (value.fract()).abs() < 1e-6 {
                format!("{}", value.round() as i64)
            } else {
                format!("{value:.1}")
            }
        }
        let mut screens = Vec::new();
        for screen in &self.data.ui_screens {
            let mut widgets = Vec::new();
            for widget in &screen.widgets {
                let mut text = String::new();
                let mut value = 0.0_f64;
                let mut max = widget.max_value.unwrap_or(1.0) as f64;
                match &widget.binding {
                    Some(pixia_ir::UiBinding::Variable { variable }) => {
                        if let Some(index) = self.variable_ids.iter().position(|id| id == variable)
                        {
                            match self.variables.get(index) {
                                Some(VariableValue::Number(n)) => {
                                    value = f64::from(*n);
                                    text = format_number(value);
                                }
                                Some(VariableValue::Bool(b)) => {
                                    value = if *b { 1.0 } else { 0.0 };
                                    text = value.to_string();
                                }
                                Some(VariableValue::Text(t)) => text = t.clone(),
                                Some(VariableValue::List(items)) => {
                                    value = items.first().copied().unwrap_or(0.0) as f64;
                                    text = items
                                        .iter()
                                        .map(|item| format_number(f64::from(*item)))
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                }
                                None => {}
                            }
                        }
                    }
                    Some(pixia_ir::UiBinding::Hearts) => {
                        value = f64::from(self.player_health());
                        max = f64::from(self.player_max_health()).max(1.0);
                        text = format_number(value);
                    }
                    Some(pixia_ir::UiBinding::Timer) => {
                        let seconds = self.tick_count() as f64 / 60.0;
                        value = seconds;
                        max = widget.max_value.unwrap_or(0.0) as f64;
                        let total = seconds.floor() as u64;
                        text = format!("{}:{:02}", total / 60, total % 60);
                    }
                    None => {}
                }
                widgets.push(serde_json::json!({
                    "id": widget.id.raw(),
                    "text": text,
                    "value": value,
                    "max": max,
                    "visible": widget.visible,
                }));
            }
            screens.push(serde_json::json!({
                "id": screen.id.raw(),
                "widgets": widgets,
            }));
        }
        serde_json::json!({
            "screens": screens,
            "paused": self.paused,
            "tick": self.tick_count(),
            "goal": self.goal_reached,
            "health": self.player_health(),
            "maxHealth": self.player_max_health(),
        })
        .to_string()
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
                CompileError::InvalidScript(_) => "script",
                CompileError::UnreachableRunnerChunk(_) => "validation",
            };
            RuntimeCompileResponse::error(RuntimeErrorInfo::new(code, error.to_string()))
        }
    }
}

/// Versioned dual-input replay format v2 (stage 46).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayV2 {
    pub format_version: u32,
    pub seed: u64,
    pub tick_hz: u32,
    pub inputs: Vec<[u32; 2]>,
}

/// Shared-screen camera framing math for two players (stage 46).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoPlayerFrame {
    pub center_x: f32,
    pub center_y: f32,
    pub zoom: f32,
}

/// Frames both players in a shared viewport with padding, clamped to zoom
/// 0.25..=2.0; pure function so it is deterministic and testable.
pub fn frame_two_players(
    p1: (f32, f32),
    p2: (f32, f32),
    viewport: (f32, f32),
    bounds: (f32, f32),
    padding: f32,
) -> TwoPlayerFrame {
    let min_x = p1.0.min(p2.0) - padding;
    let max_x = p1.0.max(p2.0) + padding;
    let min_y = p1.1.min(p2.1) - padding;
    let max_y = p1.1.max(p2.1) + padding;
    let span_x = (max_x - min_x).max(64.0);
    let span_y = (max_y - min_y).max(64.0);
    let zoom = (viewport.0 / span_x)
        .min(viewport.1 / span_y)
        .clamp(0.25, 2.0);
    let center_x = ((min_x + max_x) * 0.5).clamp(0.0, bounds.0.max(0.0));
    let center_y = ((min_y + max_y) * 0.5).clamp(0.0, bounds.1.max(0.0));
    TwoPlayerFrame {
        center_x,
        center_y,
        zoom,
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

            script: None,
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

            script: None,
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

    fn timing_animation(loop_mode: LoopMode, blend: pixia_ir::AnimationBlend) -> Animation {
        Animation {
            id: Id(1),
            name: "Timing".into(),
            asset: Id(2),
            frames: vec![0, 1, 2, 3],
            fps: 10.0,
            loop_mode,
            blend,
            events: Vec::new(),
        }
    }

    #[test]
    fn loop_modes_map_ticks_to_discrete_sheet_frames_deterministically() {
        let looped = timing_animation(LoopMode::Loop, pixia_ir::AnimationBlend::Snap);
        let once = timing_animation(LoopMode::Once, pixia_ir::AnimationBlend::Snap);
        let ping = timing_animation(LoopMode::PingPong, pixia_ir::AnimationBlend::Snap);
        // 10 FPS at 60 Hz = one sheet frame every 6 ticks, never interpolated.
        let positions: Vec<usize> = (0..30).map(|t| animation_position(&looped, t)).collect();
        assert_eq!(
            positions,
            vec![
                0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0,
                0, 0
            ]
        );
        let once_positions: Vec<usize> = (0..30).map(|t| animation_position(&once, t)).collect();
        assert_eq!(once_positions[..18], positions[..18]);
        assert!(once_positions[18..].iter().all(|pos| *pos == 3));
        let ping_positions: Vec<usize> = (0..36).map(|t| animation_position(&ping, t)).collect();
        assert_eq!(
            ping_positions,
            [0, 1, 2, 3, 2, 1]
                .iter()
                .flat_map(|frame| std::iter::repeat_n(*frame, 6))
                .collect::<Vec<_>>()
        );
        // Sprite animation always stays snappy: blend only affects UI preview,
        // never fractional sheet frame selection.
        let cross = timing_animation(LoopMode::Loop, pixia_ir::AnimationBlend::Crossfade);
        for tick in 0..60 {
            assert_eq!(
                animation_position(&cross, tick),
                animation_position(&looped, tick)
            );
        }
    }

    #[test]
    fn frame_event_condition_matches_exact_tag_and_dispatch_is_ordered() {
        let mut project = Project::new("Animation order");
        let scene_id = project.allocate_id();
        let hero_id = project.allocate_id();
        let asset_id = project.allocate_id();
        let anim_id = project.allocate_id();
        let idle_machine = project.allocate_id();
        project.assets.push(pixia_ir::Asset {
            id: asset_id,
            name: "Hero".into(),
            kind: pixia_ir::AssetKind::Sprite,
            path: "assets/hero.png".into(),
            source: "original".into(),
            licence: "CC0-1.0".into(),
            frames: 2,
        });
        project.animations.push(Animation {
            id: anim_id,
            name: "Idle".into(),
            asset: asset_id,
            frames: vec![0, 1],
            fps: 30.0,
            loop_mode: LoopMode::Loop,
            blend: pixia_ir::AnimationBlend::Snap,
            events: vec![
                pixia_ir::FrameEvent {
                    frame: 0,
                    kind: "footstep".into(),
                },
                pixia_ir::FrameEvent {
                    frame: 1,
                    kind: "breath".into(),
                },
            ],
        });
        project.state_machines.push(pixia_ir::StateMachine {
            id: idle_machine,
            name: "Hero".into(),
            owner: None,
            initial: "idle".into(),
            states: vec![pixia_ir::AnimState {
                name: "idle".into(),
                animation: anim_id,
                transitions: Vec::new(),
            }],
        });
        let mut hero = Entity::new(hero_id, "Hero", Transform::default());
        hero.components.push(Component::Sprite(pixia_ir::Sprite {
            asset: Some(asset_id),
            ..Default::default()
        }));
        let mut scene = Scene::new(scene_id, "Level");
        scene.entities.push(hero);
        project.scenes.push(scene);
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(11)).unwrap();
        for _ in 0..8 {
            engine.step();
        }
        let log = engine.animation_event_log();
        assert_eq!(
            log,
            &["footstep", "breath", "footstep", "breath"],
            "events fire once in declaration order on frame entry, never twice"
        );
        assert_eq!(engine.last_animation_event(), "breath");
        assert_eq!(engine.animation_event_serial(), 4);
    }
    #[test]
    fn compiled_tile_properties_drive_slope_climb_through_runtime_engine() {
        let mut project = Project::new("Slope Runtime");
        let scene_id = project.allocate_id();
        let hero_id = project.allocate_id();
        let layer_id = project.allocate_id();
        let slope_tile = 5u16;
        project.tile_properties.push(pixia_ir::TilePropertiesEntry {
            tile: slope_tile,
            properties: pixia_ir::TileProperties {
                solid: false,
                one_way: false,
                slope: pixia_ir::SlopeKind::UpRight,
                hazard: false,
                trigger: false,
                ladder: false,
                ice: false,
                conveyor: 0.0,
                spring: false,
                spring_power: 520.0,
                water: false,
            },
        });
        let mut layer =
            pixia_ir::TileLayer::new(layer_id, "Ground", pixia_ir::TileLayerKind::Ground);
        for x in 0..30 {
            layer.set_tile(x, 13, 1);
        }
        for x in 11..22 {
            layer.set_tile(x, 12, 1);
        }
        layer.set_tile(10, 12, slope_tile);
        let mut hero = Entity::new(
            hero_id,
            "Hero",
            Transform {
                x: 7.0 * 32.0,
                y: 13.0 * 32.0 - 32.0,
                ..Transform::default()
            },
        );
        hero.components
            .push(Component::Body(pixia_ir::Body::default()));
        hero.components.push(Component::PlatformerMotor(
            pixia_ir::PlatformerMotor::default(),
        ));
        let mut scene = Scene::new(scene_id, "Level");
        scene.layers.push(layer);
        scene.entities.push(hero);
        project.scenes.push(scene);
        let (_compiled, mut engine) =
            RuntimeEngine::compile_and_start(&project, &[], Some(9)).unwrap();
        engine.set_input(0);
        for _ in 0..4 {
            engine.step();
        }
        let start_y = engine.state_floats()[2];
        engine.set_input(pixia_physics::ACTION_RIGHT);
        for _ in 0..110 {
            engine.step();
        }
        let state = engine.state_floats();
        assert!(
            state[2] < start_y - 8.0,
            "hero climbed the slope: y={}",
            state[2]
        );
        assert!(
            state[1] > 11.0 * 32.0,
            "hero reached the raised platform: x={}",
            state[1]
        );
    }
}
