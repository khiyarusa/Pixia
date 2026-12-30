use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Stable identity within one project. Never reused, allocated by Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(pub u64);

impl Id {
    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Default for Size {
    fn default() -> Self {
        Self {
            width: 960,
            height: 540,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            flip_x: false,
            flip_y: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sprite {
    pub asset: Option<Id>,
    pub frame: u32,
    pub tint: String,
    pub opacity: f32,
    pub sorting_layer: i32,
    pub order_in_layer: i32,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            asset: None,
            frame: 0,
            tint: "#ffffff".to_string(),
            opacity: 1.0,
            sorting_layer: 0,
            order_in_layer: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BodyKind {
    Static,
    Kinematic,
    Dynamic,
}

impl BodyKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::Kinematic => "kinematic",
            Self::Dynamic => "dynamic",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "static" => Some(Self::Static),
            "kinematic" => Some(Self::Kinematic),
            "dynamic" => Some(Self::Dynamic),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BodyShape {
    Aabb,
    Circle,
    Capsule,
}

impl BodyShape {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Aabb => "aabb",
            Self::Circle => "circle",
            Self::Capsule => "capsule",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "aabb" => Some(Self::Aabb),
            "circle" => Some(Self::Circle),
            "capsule" => Some(Self::Capsule),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Body {
    pub kind: BodyKind,
    pub shape: BodyShape,
    pub width: f32,
    pub height: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub layer: u32,
    pub mask: u32,
    #[serde(default)]
    pub trigger: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            kind: BodyKind::Dynamic,
            shape: BodyShape::Aabb,
            width: 32.0,
            height: 32.0,
            offset_x: 0.0,
            offset_y: 0.0,
            layer: 1,
            mask: u32::MAX,
            trigger: false,
        }
    }
}

fn default_gravity() -> f32 {
    1800.0
}

fn default_fall_multiplier() -> f32 {
    1.6
}

fn default_apex_hang() -> f32 {
    0.5
}

fn default_apex_threshold() -> f32 {
    60.0
}

fn default_ground_accel() -> f32 {
    4000.0
}

fn default_air_accel() -> f32 {
    2600.0
}

fn default_friction() -> f32 {
    2600.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformerMotor {
    pub move_speed: f32,
    pub jump_power: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub max_fall: f32,
    #[serde(default = "default_gravity")]
    pub gravity: f32,
    #[serde(default = "default_fall_multiplier")]
    pub fall_multiplier: f32,
    #[serde(default = "default_apex_hang")]
    pub apex_hang: f32,
    #[serde(default = "default_apex_threshold")]
    pub apex_threshold: f32,
    #[serde(default = "default_ground_accel")]
    pub ground_accel: f32,
    #[serde(default = "default_air_accel")]
    pub air_accel: f32,
    #[serde(default = "default_friction")]
    pub friction: f32,
    #[serde(default = "default_wall_jump_power")]
    pub wall_jump_power: f32,
    #[serde(default = "default_wall_slide_speed")]
    pub wall_slide_speed: f32,
    #[serde(default = "default_dash_speed")]
    pub dash_speed: f32,
    #[serde(default = "default_dash_ticks")]
    pub dash_ticks: u32,
    #[serde(default = "default_dash_cooldown")]
    pub dash_cooldown: u32,
}

fn default_wall_jump_power() -> f32 {
    380.0
}

fn default_wall_slide_speed() -> f32 {
    90.0
}

fn default_dash_speed() -> f32 {
    460.0
}

fn default_dash_ticks() -> u32 {
    10
}

fn default_dash_cooldown() -> u32 {
    48
}

impl Default for PlatformerMotor {
    fn default() -> Self {
        Self {
            move_speed: 180.0,
            jump_power: 420.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
            max_fall: 900.0,
            gravity: default_gravity(),
            fall_multiplier: default_fall_multiplier(),
            apex_hang: default_apex_hang(),
            apex_threshold: default_apex_threshold(),
            ground_accel: default_ground_accel(),
            air_accel: default_air_accel(),
            friction: default_friction(),
            wall_jump_power: default_wall_jump_power(),
            wall_slide_speed: default_wall_slide_speed(),
            dash_speed: default_dash_speed(),
            dash_ticks: default_dash_ticks(),
            dash_cooldown: default_dash_cooldown(),
        }
    }
}

/// Deterministic tick-based moving platform (stage 24): ping-pongs from its
/// base transform by `(amplitudeX, amplitudeY)` with a triangle wave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovingPlatform {
    #[serde(default)]
    pub amplitude_x: f32,
    #[serde(default)]
    pub amplitude_y: f32,
    #[serde(default = "default_platform_period")]
    pub period_ticks: u32,
    #[serde(default)]
    pub phase_ticks: u32,
}

fn default_platform_period() -> u32 {
    240
}

impl Default for MovingPlatform {
    fn default() -> Self {
        Self {
            amplitude_x: 0.0,
            amplitude_y: 0.0,
            period_ticks: default_platform_period(),
            phase_ticks: 0,
        }
    }
}

/// Crumbling platform (stage 24): disappears after the rider stands on it for
/// `delay_ticks`, then respawns after `respawn_ticks`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Crumble {
    #[serde(default = "default_crumble_delay")]
    pub delay_ticks: u32,
    #[serde(default = "default_crumble_respawn")]
    pub respawn_ticks: u32,
}

fn default_crumble_delay() -> u32 {
    36
}

fn default_crumble_respawn() -> u32 {
    150
}

impl Default for Crumble {
    fn default() -> Self {
        Self {
            delay_ticks: default_crumble_delay(),
            respawn_ticks: default_crumble_respawn(),
        }
    }
}

/// Top-down 8-direction motor (stage 20). Diagonal speed is normalised;
/// aim is tracked separately from movement in the runtime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopDownMotor {
    #[serde(default = "default_topdown_speed")]
    pub move_speed: f32,
    #[serde(default = "default_topdown_accel")]
    pub acceleration: f32,
    #[serde(default = "default_topdown_friction")]
    pub friction: f32,
    #[serde(default = "default_topdown_push")]
    pub push_strength: f32,
}

fn default_topdown_speed() -> f32 {
    190.0
}

fn default_topdown_accel() -> f32 {
    2400.0
}

fn default_topdown_friction() -> f32 {
    2600.0
}

fn default_topdown_push() -> f32 {
    140.0
}

impl Default for TopDownMotor {
    fn default() -> Self {
        Self {
            move_speed: default_topdown_speed(),
            acceleration: default_topdown_accel(),
            friction: default_topdown_friction(),
            push_strength: default_topdown_push(),
        }
    }
}

/// Endless-runner auto-run motor preset (stage 21): auto-runs right, ramps
/// from `baseSpeed` to `maxSpeed`, jumps on jump press and slides on down.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerMotor {
    #[serde(default = "default_runner_base_speed")]
    pub base_speed: f32,
    #[serde(default = "default_runner_max_speed")]
    pub max_speed: f32,
    #[serde(default = "default_runner_ramp")]
    pub speed_ramp: f32,
    #[serde(default = "default_runner_jump")]
    pub jump_power: f32,
    #[serde(default = "default_runner_gravity")]
    pub gravity: f32,
    #[serde(default = "default_runner_slide")]
    pub slide_seconds: f32,
}

fn default_runner_base_speed() -> f32 {
    240.0
}

fn default_runner_max_speed() -> f32 {
    440.0
}

fn default_runner_ramp() -> f32 {
    4.0
}

fn default_runner_jump() -> f32 {
    640.0
}

fn default_runner_gravity() -> f32 {
    1900.0
}

fn default_runner_slide() -> f32 {
    0.55
}

impl Default for RunnerMotor {
    fn default() -> Self {
        Self {
            base_speed: default_runner_base_speed(),
            max_speed: default_runner_max_speed(),
            speed_ramp: default_runner_ramp(),
            jump_power: default_runner_jump(),
            gravity: default_runner_gravity(),
            slide_seconds: default_runner_slide(),
        }
    }
}

/// Grid-based puzzle actor marker (stage 22): deterministic cell movement
/// separate from the physics tick. `par_moves` drives the 3-star rating.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridMotor {
    #[serde(default = "default_grid_par")]
    pub par_moves: u32,
}

fn default_grid_par() -> u32 {
    20
}

impl Default for GridMotor {
    fn default() -> Self {
        Self {
            par_moves: default_grid_par(),
        }
    }
}

/// Maximum gap width (tiles) the runner jump can clear at base speed.
pub const RUNNER_MAX_GAP_TILES: u32 = 4;
/// Maximum ground obstacle height (tiles) the runner jump can clear.
pub const RUNNER_MAX_JUMP_TILES: u32 = 2;
/// Runner chunk tile size in pixels.
pub const RUNNER_TILE: f32 = 32.0;

/// One procedural runner chunk template (stage 21). Chunks are selected by
/// difficulty band and laid end to end by the seeded runtime spawner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerChunk {
    pub id: Id,
    pub name: String,
    /// Total chunk length in 32px tiles (12..=40).
    pub width_tiles: u32,
    /// Difficulty band 0..=1 used by the spawner curve.
    pub difficulty: f32,
    /// Tile offset where the gap starts (must leave a landing run before it).
    pub gap_start: u32,
    /// Gap width in tiles (0..=RUNNER_MAX_GAP_TILES).
    pub gap_tiles: u32,
    /// Tile offset of the ground obstacle to jump over (0 = none).
    pub obstacle_tile: u32,
    /// Obstacle height in tiles (0..=RUNNER_MAX_JUMP_TILES).
    pub obstacle_height: u32,
    /// Tile offset of the overhead bar to slide under (0 = none).
    pub slide_tile: u32,
    /// Clearance under the overhead bar in tiles (1..=2).
    pub slide_clearance: u32,
    /// Number of coins placed over the chunk (0..=3).
    pub coins: u32,
}

impl RunnerChunk {
    /// Requires: caller supplies valid geometry; used by tests/templates.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: Id,
        name: impl Into<String>,
        width_tiles: u32,
        difficulty: f32,
        gap_start: u32,
        gap_tiles: u32,
        obstacle_tile: u32,
        obstacle_height: u32,
        slide_tile: u32,
        slide_clearance: u32,
        coins: u32,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            width_tiles,
            difficulty,
            gap_start,
            gap_tiles,
            obstacle_tile,
            obstacle_height,
            slide_tile,
            slide_clearance,
            coins,
        }
    }
}

/// One arena-shooter wave (stage 23): enemies spawn over time, each wave can
/// drop health/weapon pickups. Boss stats live in [`ShooterBoss`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShooterWave {
    pub name: String,
    /// Number of enemies spawned in this wave (1..=40).
    pub enemies: u32,
    /// Ticks between enemy spawns (1..=600).
    pub interval_ticks: u32,
    /// Enemy hit points (0.5..=500).
    pub enemy_hp: f32,
    /// Enemy chase speed in px/s (0..=600).
    pub enemy_speed: f32,
    /// Ticks between enemy shots (1..=600).
    pub enemy_fire_ticks: u32,
    /// Number of pickup orbs dropped during the wave (0..=8).
    pub pickups: u32,
}

/// Arena-shooter boss definition (stage 23): two phases triggered by health
/// fraction, radial + aimed patterns depending on phase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShooterBoss {
    pub hp: f32,
    pub speed: f32,
    /// Health fraction at or below which phase 2 starts (0.05..=0.95).
    pub phase2_at: f32,
    pub fire_interval: u32,
    pub bullet_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub max: f32,
    pub current: f32,
    pub invincible_time: f32,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            max: 100.0,
            current: 100.0,
            invincible_time: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    pub amount: f32,
    pub knockback: f32,
    pub team: String,
}

impl Default for Damage {
    fn default() -> Self {
        Self {
            amount: 1.0,
            knockback: 180.0,
            team: "neutral".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Collectible {
    pub variable: Option<Id>,
    pub amount: f32,
    pub respawn: bool,
}

impl Default for Collectible {
    fn default() -> Self {
        Self {
            variable: None,
            amount: 1.0,
            respawn: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub tags: Vec<String>,
}

fn default_camera_target_weight() -> f32 {
    1.0
}

fn default_camera_target_lookahead() -> f32 {
    80.0
}

/// Marks an entity as an extra camera focus point; runtime blends weighted
/// targets into the camera centre (stage 15).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraTarget {
    #[serde(default = "default_camera_target_weight")]
    pub weight: f32,
    #[serde(default = "default_camera_target_lookahead")]
    pub lookahead: f32,
}

impl Default for CameraTarget {
    fn default() -> Self {
        Self {
            weight: default_camera_target_weight(),
            lookahead: default_camera_target_lookahead(),
        }
    }
}

fn default_sound_volume() -> f32 {
    0.8
}

/// Positional or looping sound attached to an entity (stage 16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundEmitter {
    pub clip: String,
    #[serde(default = "default_sound_volume")]
    pub volume: f32,
    #[serde(default, rename = "loop")]
    pub looping: bool,
    #[serde(default = "default_true")]
    pub spatial: bool,
}

impl Default for SoundEmitter {
    fn default() -> Self {
        Self {
            clip: String::new(),
            volume: default_sound_volume(),
            looping: false,
            spatial: true,
        }
    }
}

/// Enemy brain preset (stage 25): card-readable archetypes with perception.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiPreset {
    #[default]
    Patrol,
    Chase,
    Flee,
    Guard,
    Shoot,
    Leap,
}

impl AiPreset {
    pub const ALL: [Self; 6] = [
        Self::Patrol,
        Self::Chase,
        Self::Flee,
        Self::Guard,
        Self::Shoot,
        Self::Leap,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Patrol => "patrol",
            Self::Chase => "chase",
            Self::Flee => "flee",
            Self::Guard => "guard",
            Self::Shoot => "shoot",
            Self::Leap => "leap",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "patrol" => Some(Self::Patrol),
            "chase" => Some(Self::Chase),
            "flee" => Some(Self::Flee),
            "guard" => Some(Self::Guard),
            "shoot" => Some(Self::Shoot),
            "leap" => Some(Self::Leap),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiWaypoint {
    pub x: f32,
    pub y: f32,
}

fn default_perception_radius() -> f32 {
    180.0
}

fn default_ai_speed() -> f32 {
    60.0
}

pub fn default_difficulty() -> f32 {
    1.0
}

fn default_attack_range() -> f32 {
    32.0
}

fn default_attack_cooldown() -> u32 {
    60
}

fn default_projectile_speed() -> f32 {
    220.0
}

fn default_line_of_sight() -> bool {
    true
}

/// Card-readable enemy brain with perception, path hints and difficulty knob
/// (stage 25). Runtime perception uses a tick-staggered spatial hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnemyAi {
    #[serde(default)]
    pub preset: AiPreset,
    #[serde(default = "default_perception_radius")]
    pub perception_radius: f32,
    #[serde(default = "default_ai_speed")]
    pub speed: f32,
    #[serde(default = "default_difficulty")]
    pub difficulty: f32,
    #[serde(default = "default_attack_range")]
    pub attack_range: f32,
    #[serde(default = "default_attack_cooldown")]
    pub attack_cooldown_ticks: u32,
    #[serde(default = "default_projectile_speed")]
    pub projectile_speed: f32,
    #[serde(default = "default_line_of_sight")]
    pub line_of_sight: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projectile: Option<Id>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<AiWaypoint>,
}

impl Default for EnemyAi {
    fn default() -> Self {
        Self {
            preset: AiPreset::Patrol,
            perception_radius: default_perception_radius(),
            speed: default_ai_speed(),
            difficulty: default_difficulty(),
            attack_range: default_attack_range(),
            attack_cooldown_ticks: default_attack_cooldown(),
            projectile_speed: default_projectile_speed(),
            line_of_sight: default_line_of_sight(),
            projectile: None,
            waypoints: Vec::new(),
        }
    }
}

fn default_boss_interval() -> u32 {
    45
}

/// One boss phase: a stack of ordinary behaviour cards executed in sequence
/// when the boss health fraction is at or below `hp_ratio` (stage 25).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossPhase {
    pub name: String,
    pub hp_ratio: f32,
    #[serde(default = "default_boss_interval")]
    pub interval_ticks: u32,
    #[serde(default)]
    pub cards: Vec<BehaviourCard>,
}

impl Default for BossPhase {
    fn default() -> Self {
        Self {
            name: "Phase 1".to_string(),
            hp_ratio: 1.0,
            interval_ticks: default_boss_interval(),
            cards: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BossPattern {
    #[serde(default = "default_boss_phases")]
    pub phases: Vec<BossPhase>,
}

fn default_boss_phases() -> Vec<BossPhase> {
    vec![BossPhase::default()]
}

impl Default for BossPattern {
    fn default() -> Self {
        Self {
            phases: default_boss_phases(),
        }
    }
}

/// Particle effect preset shared by emitters, burst cards and weather
/// (stage 26). All particles are visual-only and pooled in the Rust runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ParticlePreset {
    #[default]
    Explosion,
    Sparkle,
    Dust,
    Rain,
    Snow,
    Fireflies,
}

impl ParticlePreset {
    pub const ALL: [Self; 6] = [
        Self::Explosion,
        Self::Sparkle,
        Self::Dust,
        Self::Rain,
        Self::Snow,
        Self::Fireflies,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Explosion => "explosion",
            Self::Sparkle => "sparkle",
            Self::Dust => "dust",
            Self::Rain => "rain",
            Self::Snow => "snow",
            Self::Fireflies => "fireflies",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "explosion" => Some(Self::Explosion),
            "sparkle" => Some(Self::Sparkle),
            "dust" => Some(Self::Dust),
            "rain" => Some(Self::Rain),
            "snow" => Some(Self::Snow),
            "fireflies" => Some(Self::Fireflies),
            _ => None,
        }
    }
}

fn default_emitter_rate() -> f32 {
    24.0
}
fn default_emitter_lifetime() -> f32 {
    0.8
}
fn default_emitter_speed() -> f32 {
    120.0
}
fn default_emitter_spread() -> f32 {
    360.0
}
fn default_emitter_size() -> f32 {
    4.0
}
fn default_emitter_color() -> String {
    "#ffd166".to_string()
}

/// Continuous particle emitter attached to an entity (stage 26).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticleEmitter {
    #[serde(default)]
    pub preset: ParticlePreset,
    #[serde(default = "default_emitter_rate")]
    pub rate: f32,
    #[serde(default = "default_emitter_lifetime")]
    pub lifetime: f32,
    #[serde(default = "default_emitter_speed")]
    pub speed: f32,
    #[serde(default = "default_emitter_spread")]
    pub spread: f32,
    #[serde(default = "default_emitter_size")]
    pub size: f32,
    #[serde(default = "default_emitter_color")]
    pub color: String,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default = "default_true")]
    pub visual_only: bool,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self {
            preset: ParticlePreset::Explosion,
            rate: default_emitter_rate(),
            lifetime: default_emitter_lifetime(),
            speed: default_emitter_speed(),
            spread: default_emitter_spread(),
            size: default_emitter_size(),
            color: default_emitter_color(),
            active: true,
            visual_only: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeatherKind {
    #[default]
    None,
    Rain,
    Snow,
    Fireflies,
}

impl WeatherKind {
    pub const ALL: [Self; 4] = [Self::None, Self::Rain, Self::Snow, Self::Fireflies];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Rain => "rain",
            Self::Snow => "snow",
            Self::Fireflies => "fireflies",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "none" => Some(Self::None),
            "rain" => Some(Self::Rain),
            "snow" => Some(Self::Snow),
            "fireflies" => Some(Self::Fireflies),
            _ => None,
        }
    }
}

fn default_weather_intensity() -> f32 {
    0.6
}

/// Scene-wide weather effect (stage 26). Visual-only, deterministic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherSettings {
    #[serde(default)]
    pub kind: WeatherKind,
    #[serde(default = "default_weather_intensity")]
    pub intensity: f32,
    #[serde(default)]
    pub wind: f32,
}

impl Default for WeatherSettings {
    fn default() -> Self {
        Self {
            kind: WeatherKind::None,
            intensity: default_weather_intensity(),
            wind: 0.0,
        }
    }
}

/// NPC interaction component (stage 27). Talking requires facing the NPC
/// within `range` world pixels; `dialogue` must reference a dialogue table id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Npc {
    pub dialogue: Id,
    #[serde(default = "default_npc_prompt_fa")]
    pub prompt_fa: String,
    #[serde(default = "default_npc_prompt_en")]
    pub prompt_en: String,
    #[serde(default = "default_npc_range")]
    pub range: f32,
}

fn default_npc_prompt_fa() -> String {
    "صحبت کن".to_string()
}

fn default_npc_prompt_en() -> String {
    "Talk".to_string()
}

fn default_npc_range() -> f32 {
    84.0
}

impl Default for Npc {
    fn default() -> Self {
        Self {
            dialogue: Id(0),
            prompt_fa: default_npc_prompt_fa(),
            prompt_en: default_npc_prompt_en(),
            range: default_npc_range(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    #[default]
    Consumable,
    Equip,
    Key,
}

impl ItemKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Consumable => "consumable",
            Self::Equip => "equip",
            Self::Key => "key",
        }
    }
}

fn default_item_stack_max() -> u32 {
    9
}

/// Inventory item definition (stage 27). Stack count lives in runtime state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDef {
    pub id: Id,
    pub name_fa: String,
    pub name_en: String,
    #[serde(default)]
    pub description_fa: String,
    #[serde(default)]
    pub description_en: String,
    #[serde(default)]
    pub kind: ItemKind,
    #[serde(default = "default_item_stack_max")]
    pub stack_max: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_variable: Option<Id>,
    #[serde(default)]
    pub use_amount: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DialogueCondition {
    VariableAtLeast { variable: Id, at_least: f32 },
    HasItem { item: Id, count: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DialogueEffect {
    AddVariable { variable: Id, amount: f32 },
    SetVariable { variable: Id, value: f32 },
    GiveItem { item: Id, count: u32 },
    StartQuest { quest: Id },
    CompleteQuest { quest: Id },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogueChoice {
    pub id: Id,
    pub text_fa: String,
    pub text_en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<DialogueCondition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<DialogueEffect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogueNode {
    pub id: Id,
    #[serde(default)]
    pub speaker: String,
    pub text_fa: String,
    pub text_en: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<DialogueChoice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<Id>,
}

/// Dialogue tree (stage 27): nodes with fa/en typewriter text, conditional
/// choices and typed effects on variable/quest/item state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dialogue {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Id>,
    #[serde(default)]
    pub nodes: Vec<DialogueNode>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogueAnalysis {
    pub warnings: Vec<String>,
    pub unreachable: Vec<Id>,
    pub dead_ends: Vec<Id>,
}

impl Dialogue {
    /// Computes dead-end and unreachable-node diagnostics without mutating.
    pub fn analyze(&self) -> DialogueAnalysis {
        let mut analysis = DialogueAnalysis::default();
        let node_ids: BTreeSet<Id> = self.nodes.iter().map(|node| node.id).collect();
        let mut reachable = BTreeSet::new();
        if let Some(start) = self.start {
            let mut stack = vec![start];
            while let Some(current) = stack.pop() {
                if !node_ids.contains(&current) || !reachable.insert(current) {
                    continue;
                }
                if let Some(node) = self.nodes.iter().find(|node| node.id == current) {
                    if let Some(next) = node.next {
                        stack.push(next);
                    }
                    for choice in &node.choices {
                        if let Some(next) = choice.next {
                            stack.push(next);
                        }
                    }
                }
            }
        }
        for node in &self.nodes {
            if !reachable.contains(&node.id) {
                analysis.unreachable.push(node.id);
                analysis.warnings.push(format!(
                    "dialogue {} node {} is unreachable from the start",
                    self.id, node.id
                ));
            }
            if node.next.is_none() && node.choices.is_empty() {
                analysis.dead_ends.push(node.id);
                analysis.warnings.push(format!(
                    "dialogue {} node {} is a dead end",
                    self.id, node.id
                ));
            }
        }
        analysis.unreachable.sort();
        analysis.dead_ends.sort();
        analysis
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestStep {
    pub text_fa: String,
    pub text_en: String,
    pub variable: Id,
    pub target: f32,
}

fn default_quest_reward_amount() -> f32 {
    1.0
}

fn default_quest_item_count() -> u32 {
    1
}

/// Quest definition (stage 27). Completing every step (or a CompleteQuest
/// effect) grants the reward variable and optional reward item once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quest {
    pub id: Id,
    pub name_fa: String,
    pub name_en: String,
    #[serde(default)]
    pub steps: Vec<QuestStep>,
    pub reward_variable: Id,
    #[serde(default = "default_quest_reward_amount")]
    pub reward_amount: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_item: Option<Id>,
    #[serde(default = "default_quest_item_count")]
    pub reward_item_count: u32,
}

/// Player-facing save system options (stage 28).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistenceSettings {
    #[serde(default = "default_true")]
    pub persist_scene_state: bool,
    #[serde(default = "default_true")]
    pub persist_quests_inventory: bool,
    #[serde(default = "default_true")]
    pub autosave_checkpoints: bool,
    #[serde(default = "default_save_slots")]
    pub save_slots: u32,
}

fn default_save_slots() -> u32 {
    3
}

impl Default for PersistenceSettings {
    fn default() -> Self {
        Self {
            persist_scene_state: true,
            persist_quests_inventory: true,
            autosave_checkpoints: true,
            save_slots: 3,
        }
    }
}

impl PersistenceSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// One level map node (stage 28): a scene card with lock + star states.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMapNode {
    pub scene: Id,
    pub title_fa: String,
    pub title_en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlock_variable: Option<Id>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars_variable: Option<Id>,
}

/// Level map screen template data (stage 28).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMap {
    pub title_fa: String,
    pub title_en: String,
    #[serde(default)]
    pub nodes: Vec<LevelMapNode>,
}

/// Mobile orientation preference for Android/phone exports (stage 41).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MobileOrientation {
    Auto,
    #[default]
    Landscape,
    Portrait,
}

impl MobileOrientation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Landscape => "landscape",
            Self::Portrait => "portrait",
        }
    }
}

/// Phone/tablet export settings (stage 41): orientation, notch safe area and
/// low-tier default on weak devices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MobileSettings {
    #[serde(default)]
    pub orientation: MobileOrientation,
    /// Logical safe-area padding (960x540 frame units) for notches/rounded corners.
    #[serde(default = "default_safe_area_inset")]
    pub safe_area_inset: u32,
    /// Default rendering/particle tier to Low on phones and weak devices.
    #[serde(default = "default_true")]
    pub default_low_tier: bool,
}

fn default_safe_area_inset() -> u32 {
    16
}

impl Default for MobileSettings {
    fn default() -> Self {
        Self {
            orientation: MobileOrientation::Landscape,
            safe_area_inset: 16,
            default_low_tier: true,
        }
    }
}

impl MobileSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Touch control kind (stage 41): analog virtual stick or press button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TouchControlKind {
    #[default]
    Joystick,
    Button,
}

/// Action a touch control feeds into the shared input mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TouchAction {
    #[default]
    Move,
    Jump,
    Dash,
    Fire,
    Pause,
    Interact,
}

/// One editable touch control placed in the 960x540 logical UI frame
/// (stage 41). Key is stable across reorders and saved projects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchControl {
    pub key: String,
    #[serde(default)]
    pub kind: TouchControlKind,
    #[serde(default)]
    pub action: TouchAction,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub label_fa: String,
    #[serde(default)]
    pub label_en: String,
}

pub const MAX_TOUCH_CONTROLS: usize = 12;

/// Default on-screen controls: left stick, jump/dash/fire buttons, readable
/// with both thumbs and kept clear of the middle play field.
pub fn default_touch_controls() -> Vec<TouchControl> {
    vec![
        TouchControl {
            key: "move".to_string(),
            kind: TouchControlKind::Joystick,
            action: TouchAction::Move,
            x: 32.0,
            y: 360.0,
            width: 132.0,
            height: 132.0,
            label_fa: "حرکت".to_string(),
            label_en: "Move".to_string(),
        },
        TouchControl {
            key: "jump".to_string(),
            kind: TouchControlKind::Button,
            action: TouchAction::Jump,
            x: 760.0,
            y: 356.0,
            width: 112.0,
            height: 112.0,
            label_fa: "پرش".to_string(),
            label_en: "Jump".to_string(),
        },
        TouchControl {
            key: "dash".to_string(),
            kind: TouchControlKind::Button,
            action: TouchAction::Dash,
            x: 850.0,
            y: 236.0,
            width: 88.0,
            height: 88.0,
            label_fa: "جهش".to_string(),
            label_en: "Dash".to_string(),
        },
        TouchControl {
            key: "fire".to_string(),
            kind: TouchControlKind::Button,
            action: TouchAction::Fire,
            x: 648.0,
            y: 404.0,
            width: 84.0,
            height: 84.0,
            label_fa: "شلیک".to_string(),
            label_en: "Fire".to_string(),
        },
    ]
}

pub fn touch_controls_are_default(controls: &[TouchControl]) -> bool {
    *controls == default_touch_controls()
}

/// Project-local agent memory notes (stage 33). Stored in the project, never
/// in the cloud; bounded and sanitized so imported projects cannot poison it.
pub const MAX_AGENT_MEMORY_NOTES: usize = 20;
pub const MAX_AGENT_MEMORY_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentKind {
    Transform,
    Sprite,
    Body,
    PlatformerMotor,
    TopDownMotor,
    RunnerMotor,
    GridMotor,
    MovingPlatform,
    Crumble,
    Health,
    Damage,
    Collectible,
    Tag,
    CameraTarget,
    SoundEmitter,
    EnemyAi,
    BossPattern,
    ParticleEmitter,
    Npc,
}

impl ComponentKind {
    pub const ALL: [Self; 19] = [
        Self::Transform,
        Self::Sprite,
        Self::Body,
        Self::PlatformerMotor,
        Self::TopDownMotor,
        Self::RunnerMotor,
        Self::GridMotor,
        Self::MovingPlatform,
        Self::Crumble,
        Self::Health,
        Self::Damage,
        Self::Collectible,
        Self::Tag,
        Self::CameraTarget,
        Self::SoundEmitter,
        Self::EnemyAi,
        Self::BossPattern,
        Self::ParticleEmitter,
        Self::Npc,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transform => "transform",
            Self::Sprite => "sprite",
            Self::Body => "body",
            Self::PlatformerMotor => "platformerMotor",
            Self::TopDownMotor => "topDownMotor",
            Self::RunnerMotor => "runnerMotor",
            Self::GridMotor => "gridMotor",
            Self::MovingPlatform => "movingPlatform",
            Self::Crumble => "crumble",
            Self::Health => "health",
            Self::Damage => "damage",
            Self::Collectible => "collectible",
            Self::Tag => "tag",
            Self::CameraTarget => "cameraTarget",
            Self::SoundEmitter => "soundEmitter",
            Self::EnemyAi => "enemyAi",
            Self::BossPattern => "bossPattern",
            Self::ParticleEmitter => "particleEmitter",
            Self::Npc => "npc",
        }
    }
}

impl std::fmt::Display for ComponentKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Component {
    Transform(Transform),
    Sprite(Sprite),
    Body(Body),
    PlatformerMotor(PlatformerMotor),
    TopDownMotor(TopDownMotor),
    RunnerMotor(RunnerMotor),
    GridMotor(GridMotor),
    MovingPlatform(MovingPlatform),
    Crumble(Crumble),
    Health(Health),
    Damage(Damage),
    Collectible(Collectible),
    Tag(Tag),
    CameraTarget(CameraTarget),
    SoundEmitter(SoundEmitter),
    EnemyAi(EnemyAi),
    BossPattern(BossPattern),
    ParticleEmitter(ParticleEmitter),
    Npc(Npc),
}

impl Component {
    pub fn kind(&self) -> ComponentKind {
        match self {
            Self::Transform(_) => ComponentKind::Transform,
            Self::Sprite(_) => ComponentKind::Sprite,
            Self::Body(_) => ComponentKind::Body,
            Self::PlatformerMotor(_) => ComponentKind::PlatformerMotor,
            Self::TopDownMotor(_) => ComponentKind::TopDownMotor,
            Self::RunnerMotor(_) => ComponentKind::RunnerMotor,
            Self::GridMotor(_) => ComponentKind::GridMotor,
            Self::MovingPlatform(_) => ComponentKind::MovingPlatform,
            Self::Crumble(_) => ComponentKind::Crumble,
            Self::Health(_) => ComponentKind::Health,
            Self::Damage(_) => ComponentKind::Damage,
            Self::Collectible(_) => ComponentKind::Collectible,
            Self::Tag(_) => ComponentKind::Tag,
            Self::CameraTarget(_) => ComponentKind::CameraTarget,
            Self::SoundEmitter(_) => ComponentKind::SoundEmitter,
            Self::EnemyAi(_) => ComponentKind::EnemyAi,
            Self::BossPattern(_) => ComponentKind::BossPattern,
            Self::ParticleEmitter(_) => ComponentKind::ParticleEmitter,
            Self::Npc(_) => ComponentKind::Npc,
        }
    }
}

/// Typed value for form/inspector field edits through `SetComponentField`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum FieldValue {
    Number(f32),
    Int(i64),
    Bool(bool),
    Text(String),
    Id(Option<Id>),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FieldError {
    #[error("{kind} has no editable field named '{field}'")]
    UnknownField { kind: ComponentKind, field: String },
    #[error("field '{field}' expects {expected}")]
    TypeMismatch {
        field: String,
        expected: &'static str,
    },
    #[error("invalid value for field '{field}': {reason}")]
    InvalidValue { field: String, reason: &'static str },
}

fn expect_number(field: &str, value: &FieldValue) -> Result<f32, FieldError> {
    match value {
        FieldValue::Number(n) => Ok(*n),
        _ => Err(FieldError::TypeMismatch {
            field: field.to_string(),
            expected: "number",
        }),
    }
}

fn expect_int(field: &str, value: &FieldValue) -> Result<i64, FieldError> {
    match value {
        FieldValue::Int(n) => Ok(*n),
        _ => Err(FieldError::TypeMismatch {
            field: field.to_string(),
            expected: "integer",
        }),
    }
}

fn expect_bool(field: &str, value: &FieldValue) -> Result<bool, FieldError> {
    match value {
        FieldValue::Bool(b) => Ok(*b),
        _ => Err(FieldError::TypeMismatch {
            field: field.to_string(),
            expected: "boolean",
        }),
    }
}

fn expect_text(field: &str, value: &FieldValue) -> Result<String, FieldError> {
    match value {
        FieldValue::Text(s) => Ok(s.clone()),
        _ => Err(FieldError::TypeMismatch {
            field: field.to_string(),
            expected: "text",
        }),
    }
}

fn expect_id(field: &str, value: &FieldValue) -> Result<Option<Id>, FieldError> {
    match value {
        FieldValue::Id(id) => Ok(*id),
        _ => Err(FieldError::TypeMismatch {
            field: field.to_string(),
            expected: "id",
        }),
    }
}

fn i64_to_u32(field: &str, value: i64) -> Result<u32, FieldError> {
    u32::try_from(value).map_err(|_| FieldError::InvalidValue {
        field: field.to_string(),
        reason: "out of u32 range",
    })
}

fn i64_to_i32(field: &str, value: i64) -> Result<i32, FieldError> {
    i32::try_from(value).map_err(|_| FieldError::InvalidValue {
        field: field.to_string(),
        reason: "out of i32 range",
    })
}

impl Component {
    /// Reads a typed field by its camelCase IR name.
    pub fn get_field(&self, field: &str) -> Result<FieldValue, FieldError> {
        use FieldValue::{Bool, Id as IdValue, Int, Number, Text};
        let unknown = || FieldError::UnknownField {
            kind: self.kind(),
            field: field.to_string(),
        };
        match self {
            Self::Transform(c) => match field {
                "x" => Ok(Number(c.x)),
                "y" => Ok(Number(c.y)),
                "rotation" => Ok(Number(c.rotation)),
                "scaleX" => Ok(Number(c.scale_x)),
                "scaleY" => Ok(Number(c.scale_y)),
                "flipX" => Ok(Bool(c.flip_x)),
                "flipY" => Ok(Bool(c.flip_y)),
                _ => Err(unknown()),
            },
            Self::Sprite(c) => match field {
                "asset" => Ok(IdValue(c.asset)),
                "frame" => Ok(Int(i64::from(c.frame))),
                "tint" => Ok(Text(c.tint.clone())),
                "opacity" => Ok(Number(c.opacity)),
                "sortingLayer" => Ok(Int(i64::from(c.sorting_layer))),
                "orderInLayer" => Ok(Int(i64::from(c.order_in_layer))),
                _ => Err(unknown()),
            },
            Self::Body(c) => match field {
                "kind" => Ok(Text(c.kind.as_str().to_string())),
                "shape" => Ok(Text(c.shape.as_str().to_string())),
                "width" => Ok(Number(c.width)),
                "height" => Ok(Number(c.height)),
                "offsetX" => Ok(Number(c.offset_x)),
                "offsetY" => Ok(Number(c.offset_y)),
                "layer" => Ok(Int(i64::from(c.layer))),
                "mask" => Ok(Int(i64::from(c.mask))),
                "trigger" => Ok(Bool(c.trigger)),
                _ => Err(unknown()),
            },
            Self::PlatformerMotor(c) => match field {
                "moveSpeed" => Ok(Number(c.move_speed)),
                "jumpPower" => Ok(Number(c.jump_power)),
                "coyoteTime" => Ok(Number(c.coyote_time)),
                "jumpBuffer" => Ok(Number(c.jump_buffer)),
                "maxFall" => Ok(Number(c.max_fall)),
                "gravity" => Ok(Number(c.gravity)),
                "fallMultiplier" => Ok(Number(c.fall_multiplier)),
                "apexHang" => Ok(Number(c.apex_hang)),
                "apexThreshold" => Ok(Number(c.apex_threshold)),
                "groundAccel" => Ok(Number(c.ground_accel)),
                "airAccel" => Ok(Number(c.air_accel)),
                "friction" => Ok(Number(c.friction)),
                "wallJumpPower" => Ok(Number(c.wall_jump_power)),
                "wallSlideSpeed" => Ok(Number(c.wall_slide_speed)),
                "dashSpeed" => Ok(Number(c.dash_speed)),
                "dashTicks" => Ok(Int(i64::from(c.dash_ticks))),
                "dashCooldown" => Ok(Int(i64::from(c.dash_cooldown))),
                _ => Err(unknown()),
            },
            Self::TopDownMotor(c) => match field {
                "moveSpeed" => Ok(Number(c.move_speed)),
                "acceleration" => Ok(Number(c.acceleration)),
                "friction" => Ok(Number(c.friction)),
                "pushStrength" => Ok(Number(c.push_strength)),
                _ => Err(unknown()),
            },
            Self::RunnerMotor(c) => match field {
                "baseSpeed" => Ok(Number(c.base_speed)),
                "maxSpeed" => Ok(Number(c.max_speed)),
                "speedRamp" => Ok(Number(c.speed_ramp)),
                "jumpPower" => Ok(Number(c.jump_power)),
                "gravity" => Ok(Number(c.gravity)),
                "slideSeconds" => Ok(Number(c.slide_seconds)),
                _ => Err(unknown()),
            },
            Self::GridMotor(c) => match field {
                "parMoves" => Ok(Int(i64::from(c.par_moves))),
                _ => Err(unknown()),
            },
            Self::MovingPlatform(c) => match field {
                "amplitudeX" => Ok(Number(c.amplitude_x)),
                "amplitudeY" => Ok(Number(c.amplitude_y)),
                "periodTicks" => Ok(Int(i64::from(c.period_ticks))),
                "phaseTicks" => Ok(Int(i64::from(c.phase_ticks))),
                _ => Err(unknown()),
            },
            Self::Crumble(c) => match field {
                "delayTicks" => Ok(Int(i64::from(c.delay_ticks))),
                "respawnTicks" => Ok(Int(i64::from(c.respawn_ticks))),
                _ => Err(unknown()),
            },
            Self::Health(c) => match field {
                "max" => Ok(Number(c.max)),
                "current" => Ok(Number(c.current)),
                "invincibleTime" => Ok(Number(c.invincible_time)),
                _ => Err(unknown()),
            },
            Self::Damage(c) => match field {
                "amount" => Ok(Number(c.amount)),
                "knockback" => Ok(Number(c.knockback)),
                "team" => Ok(Text(c.team.clone())),
                _ => Err(unknown()),
            },
            Self::Collectible(c) => match field {
                "variable" => Ok(IdValue(c.variable)),
                "amount" => Ok(Number(c.amount)),
                "respawn" => Ok(Bool(c.respawn)),
                _ => Err(unknown()),
            },
            Self::CameraTarget(c) => match field {
                "weight" => Ok(Number(c.weight)),
                "lookahead" => Ok(Number(c.lookahead)),
                _ => Err(unknown()),
            },
            Self::SoundEmitter(c) => match field {
                "clip" => Ok(Text(c.clip.clone())),
                "volume" => Ok(Number(c.volume)),
                "loop" => Ok(Bool(c.looping)),
                "spatial" => Ok(Bool(c.spatial)),
                _ => Err(unknown()),
            },
            Self::EnemyAi(c) => match field {
                "preset" => Ok(Text(c.preset.as_str().to_string())),
                "perceptionRadius" => Ok(Number(c.perception_radius)),
                "speed" => Ok(Number(c.speed)),
                "difficulty" => Ok(Number(c.difficulty)),
                "attackRange" => Ok(Number(c.attack_range)),
                "attackCooldownTicks" => Ok(Int(i64::from(c.attack_cooldown_ticks))),
                "projectileSpeed" => Ok(Number(c.projectile_speed)),
                "lineOfSight" => Ok(Bool(c.line_of_sight)),
                "projectile" => Ok(IdValue(c.projectile)),
                _ => Err(unknown()),
            },
            Self::BossPattern(_) | Self::Tag(_) | Self::ParticleEmitter(_) | Self::Npc(_) => {
                Err(unknown())
            }
        }
    }

    /// Writes a typed field by its camelCase IR name.
    pub fn set_field(&mut self, field: &str, value: &FieldValue) -> Result<(), FieldError> {
        let kind = self.kind();
        match self {
            Self::Transform(c) => match field {
                "x" => c.x = expect_number(field, value)?,
                "y" => c.y = expect_number(field, value)?,
                "rotation" => c.rotation = expect_number(field, value)?,
                "scaleX" => c.scale_x = expect_number(field, value)?,
                "scaleY" => c.scale_y = expect_number(field, value)?,
                "flipX" => c.flip_x = expect_bool(field, value)?,
                "flipY" => c.flip_y = expect_bool(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Sprite(c) => match field {
                "asset" => c.asset = expect_id(field, value)?,
                "frame" => c.frame = i64_to_u32(field, expect_int(field, value)?)?,
                "tint" => c.tint = expect_text(field, value)?,
                "opacity" => c.opacity = expect_number(field, value)?,
                "sortingLayer" => {
                    c.sorting_layer = i64_to_i32(field, expect_int(field, value)?)?;
                }
                "orderInLayer" => {
                    c.order_in_layer = i64_to_i32(field, expect_int(field, value)?)?;
                }
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Body(c) => match field {
                "kind" => {
                    let text = expect_text(field, value)?;
                    c.kind = BodyKind::parse(&text).ok_or(FieldError::InvalidValue {
                        field: field.to_string(),
                        reason: "expected static, kinematic or dynamic",
                    })?;
                }
                "shape" => {
                    let text = expect_text(field, value)?;
                    c.shape = BodyShape::parse(&text).ok_or(FieldError::InvalidValue {
                        field: field.to_string(),
                        reason: "expected aabb, circle or capsule",
                    })?;
                }
                "width" => c.width = expect_number(field, value)?,
                "height" => c.height = expect_number(field, value)?,
                "offsetX" => c.offset_x = expect_number(field, value)?,
                "offsetY" => c.offset_y = expect_number(field, value)?,
                "layer" => c.layer = i64_to_u32(field, expect_int(field, value)?)?,
                "mask" => c.mask = i64_to_u32(field, expect_int(field, value)?)?,
                "trigger" => c.trigger = expect_bool(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::PlatformerMotor(c) => match field {
                "moveSpeed" => c.move_speed = expect_number(field, value)?,
                "jumpPower" => c.jump_power = expect_number(field, value)?,
                "coyoteTime" => c.coyote_time = expect_number(field, value)?,
                "jumpBuffer" => c.jump_buffer = expect_number(field, value)?,
                "maxFall" => c.max_fall = expect_number(field, value)?,
                "gravity" => c.gravity = expect_number(field, value)?,
                "fallMultiplier" => c.fall_multiplier = expect_number(field, value)?,
                "apexHang" => c.apex_hang = expect_number(field, value)?,
                "apexThreshold" => c.apex_threshold = expect_number(field, value)?,
                "groundAccel" => c.ground_accel = expect_number(field, value)?,
                "airAccel" => c.air_accel = expect_number(field, value)?,
                "friction" => c.friction = expect_number(field, value)?,
                "wallJumpPower" => c.wall_jump_power = expect_number(field, value)?,
                "wallSlideSpeed" => c.wall_slide_speed = expect_number(field, value)?,
                "dashSpeed" => c.dash_speed = expect_number(field, value)?,
                "dashTicks" => c.dash_ticks = i64_to_u32(field, expect_int(field, value)?)?,
                "dashCooldown" => {
                    c.dash_cooldown = i64_to_u32(field, expect_int(field, value)?)?;
                }
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::TopDownMotor(c) => match field {
                "moveSpeed" => c.move_speed = expect_number(field, value)?,
                "acceleration" => c.acceleration = expect_number(field, value)?,
                "friction" => c.friction = expect_number(field, value)?,
                "pushStrength" => c.push_strength = expect_number(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::RunnerMotor(c) => match field {
                "baseSpeed" => c.base_speed = expect_number(field, value)?,
                "maxSpeed" => c.max_speed = expect_number(field, value)?,
                "speedRamp" => c.speed_ramp = expect_number(field, value)?,
                "jumpPower" => c.jump_power = expect_number(field, value)?,
                "gravity" => c.gravity = expect_number(field, value)?,
                "slideSeconds" => c.slide_seconds = expect_number(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::GridMotor(c) => match field {
                "parMoves" => {
                    let parsed = expect_int(field, value)?;
                    if !(0..=1000).contains(&parsed) {
                        return Err(FieldError::InvalidValue {
                            field: field.to_string(),
                            reason: "must be between 0 and 1000",
                        });
                    }
                    c.par_moves = parsed as u32;
                }
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::MovingPlatform(c) => match field {
                "amplitudeX" => c.amplitude_x = expect_number(field, value)?,
                "amplitudeY" => c.amplitude_y = expect_number(field, value)?,
                "periodTicks" => {
                    let parsed = expect_int(field, value)?;
                    if !(2..=1200).contains(&parsed) {
                        return Err(FieldError::InvalidValue {
                            field: field.to_string(),
                            reason: "must be between 2 and 1200",
                        });
                    }
                    c.period_ticks = parsed as u32;
                }
                "phaseTicks" => c.phase_ticks = i64_to_u32(field, expect_int(field, value)?)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Crumble(c) => match field {
                "delayTicks" => {
                    let parsed = expect_int(field, value)?;
                    if !(1..=600).contains(&parsed) {
                        return Err(FieldError::InvalidValue {
                            field: field.to_string(),
                            reason: "must be between 1 and 600",
                        });
                    }
                    c.delay_ticks = parsed as u32;
                }
                "respawnTicks" => {
                    let parsed = expect_int(field, value)?;
                    if !(1..=1800).contains(&parsed) {
                        return Err(FieldError::InvalidValue {
                            field: field.to_string(),
                            reason: "must be between 1 and 1800",
                        });
                    }
                    c.respawn_ticks = parsed as u32;
                }
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Health(c) => match field {
                "max" => c.max = expect_number(field, value)?,
                "current" => c.current = expect_number(field, value)?,
                "invincibleTime" => c.invincible_time = expect_number(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Damage(c) => match field {
                "amount" => c.amount = expect_number(field, value)?,
                "knockback" => c.knockback = expect_number(field, value)?,
                "team" => c.team = expect_text(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::Collectible(c) => match field {
                "variable" => c.variable = expect_id(field, value)?,
                "amount" => c.amount = expect_number(field, value)?,
                "respawn" => c.respawn = expect_bool(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::CameraTarget(c) => match field {
                "weight" => c.weight = expect_number(field, value)?,
                "lookahead" => c.lookahead = expect_number(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::SoundEmitter(c) => match field {
                "clip" => c.clip = expect_text(field, value)?,
                "volume" => c.volume = expect_number(field, value)?,
                "loop" => c.looping = expect_bool(field, value)?,
                "spatial" => c.spatial = expect_bool(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::EnemyAi(c) => match field {
                "preset" => {
                    let text = expect_text(field, value)?;
                    c.preset = AiPreset::parse(&text).ok_or(FieldError::InvalidValue {
                        field: field.to_string(),
                        reason: "expected patrol, chase, flee, guard, shoot or leap",
                    })?;
                }
                "perceptionRadius" => c.perception_radius = expect_number(field, value)?,
                "speed" => c.speed = expect_number(field, value)?,
                "difficulty" => c.difficulty = expect_number(field, value)?,
                "attackRange" => c.attack_range = expect_number(field, value)?,
                "attackCooldownTicks" => {
                    c.attack_cooldown_ticks = i64_to_u32(field, expect_int(field, value)?)?
                }
                "projectileSpeed" => c.projectile_speed = expect_number(field, value)?,
                "lineOfSight" => c.line_of_sight = expect_bool(field, value)?,
                "projectile" => c.projectile = expect_id(field, value)?,
                _ => {
                    return Err(FieldError::UnknownField {
                        kind,
                        field: field.to_string(),
                    })
                }
            },
            Self::BossPattern(_) | Self::Tag(_) | Self::ParticleEmitter(_) | Self::Npc(_) => {
                return Err(FieldError::UnknownField {
                    kind,
                    field: field.to_string(),
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    pub id: Id,
    pub name: String,
    pub components: Vec<Component>,
}

impl Entity {
    /// Convenience constructor: a fresh entity always starts with a Transform.
    pub fn new(id: Id, name: impl Into<String>, transform: Transform) -> Self {
        Self {
            id,
            name: name.into(),
            components: vec![Component::Transform(transform)],
        }
    }

    pub fn component(&self, kind: ComponentKind) -> Option<&Component> {
        self.components.iter().find(|c| c.kind() == kind)
    }

    pub fn component_mut(&mut self, kind: ComponentKind) -> Option<&mut Component> {
        self.components.iter_mut().find(|c| c.kind() == kind)
    }
}

fn default_true() -> bool {
    true
}

fn default_camera_stiffness() -> f32 {
    6.0
}

fn default_camera_lookahead() -> f32 {
    80.0
}

fn default_deadzone_x() -> f32 {
    0.1
}

fn default_deadzone_y() -> f32 {
    0.08
}

fn default_camera_zoom() -> f32 {
    1.0
}

fn default_shake_decay() -> f32 {
    1.8
}

/// Rectangular region that smoothly changes the camera zoom while the target
/// is inside it (stage 15).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoomZone {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub zoom: f32,
}

/// Scene camera configuration: smooth follow, deadzone, bounds, shake, zoom.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraSettings {
    #[serde(default = "default_true")]
    pub follow: bool,
    #[serde(default = "default_camera_stiffness")]
    pub stiffness: f32,
    #[serde(default = "default_camera_lookahead")]
    pub lookahead: f32,
    #[serde(default = "default_deadzone_x")]
    pub deadzone_x: f32,
    #[serde(default = "default_deadzone_y")]
    pub deadzone_y: f32,
    #[serde(default = "default_true")]
    pub bounds: bool,
    #[serde(default = "default_camera_zoom")]
    pub zoom: f32,
    #[serde(default = "default_true")]
    pub pixel_perfect: bool,
    #[serde(default = "default_shake_decay")]
    pub shake_decay: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zoom_zones: Vec<ZoomZone>,
    /// Room-based camera: snap/present one named room at a time (stage 20).
    #[serde(default, skip_serializing_if = "is_false")]
    pub room_mode: bool,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            follow: true,
            stiffness: default_camera_stiffness(),
            lookahead: default_camera_lookahead(),
            deadzone_x: default_deadzone_x(),
            deadzone_y: default_deadzone_y(),
            bounds: true,
            zoom: default_camera_zoom(),
            pixel_perfect: true,
            shake_decay: default_shake_decay(),
            zoom_zones: Vec::new(),
            room_mode: false,
        }
    }
}

impl CameraSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn default_audio_master() -> f32 {
    1.0
}

fn default_audio_music() -> f32 {
    0.8
}

fn default_audio_sfx() -> f32 {
    0.9
}

fn default_audio_ui() -> f32 {
    0.8
}

fn default_audio_crossfade() -> f32 {
    0.6
}

/// Project-wide audio buses, crossfade/loop settings and blur behaviour (stage 16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSettings {
    #[serde(default = "default_audio_master")]
    pub master_volume: f32,
    #[serde(default = "default_audio_music")]
    pub music_volume: f32,
    #[serde(default = "default_audio_sfx")]
    pub sfx_volume: f32,
    #[serde(default = "default_audio_ui")]
    pub ui_volume: f32,
    #[serde(default = "default_true")]
    pub muted_on_blur: bool,
    #[serde(default = "default_audio_crossfade")]
    pub crossfade: f32,
    #[serde(default)]
    pub loop_start: f32,
    #[serde(default)]
    pub loop_end: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: default_audio_master(),
            music_volume: default_audio_music(),
            sfx_volume: default_audio_sfx(),
            ui_volume: default_audio_ui(),
            muted_on_blur: true,
            crossfade: default_audio_crossfade(),
            loop_start: 0.0,
            loop_end: 0.0,
        }
    }
}

impl AudioSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Named rectangular room inside a scene (stage 20). Room camera and the
/// minimap use these bounds; rooms must not overlap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: Id,
    pub name: String,
    pub size: Size,
    pub background: Option<String>,
    pub entities: Vec<Entity>,
    pub layers: Vec<TileLayer>,
    #[serde(default, skip_serializing_if = "CameraSettings::is_default")]
    pub camera: CameraSettings,
    /// Optional Music asset played while this scene is active (stage 16).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<Id>,
    /// Optional named rooms for room camera transitions and minimap (stage 20).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<Room>,
    /// Y-sort sprites by feet position (stable tie-break by Id, stage 20).
    #[serde(default, skip_serializing_if = "is_false")]
    pub y_sort: bool,
    /// Show the room minimap overlay while playing (stage 20).
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_minimap: bool,
    /// Weather particle effect for this scene (stage 26).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weather: Option<WeatherSettings>,
}

impl Scene {
    pub fn new(id: Id, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            size: Size::default(),
            background: None,
            entities: Vec::new(),
            layers: Vec::new(),
            camera: CameraSettings::default(),
            music: None,
            rooms: Vec::new(),
            y_sort: false,
            show_minimap: false,
            weather: None,
        }
    }
}

/// Sparse chunked tilemap storage (docs/03): 32×32 chunks, only non-empty cells.
pub const TILE_CHUNK_SIZE: u32 = 32;
pub const DEFAULT_TILE_SIZE: u32 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TileLayerKind {
    Ground,
    Decoration,
    Collision,
    Foreground,
}

impl TileLayerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ground => "ground",
            Self::Decoration => "decoration",
            Self::Collision => "collision",
            Self::Foreground => "foreground",
        }
    }
}

/// One painted tile. `x`/`y` are world tile coordinates in commands and local
/// 0..31 coordinates inside [`TileChunk::cells`]. `tile == 0` means empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileCell {
    pub x: u32,
    pub y: u32,
    pub tile: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileChunk {
    pub x: u32,
    pub y: u32,
    /// Non-empty cells sorted canonically by `(y, x)`; local coordinates 0..31.
    pub cells: Vec<TileCell>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum AutotileMode {
    #[default]
    None,
    Full256,
    Blob47,
}

impl AutotileMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Full256 => "full256",
            Self::Blob47 => "blob47",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SlopeKind {
    #[default]
    None,
    /// Surface rises to the right (low on the left edge, high on the right).
    UpRight,
    /// Surface rises to the left (high on the left edge, low on the right).
    UpLeft,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileProperties {
    #[serde(default)]
    pub solid: bool,
    #[serde(default)]
    pub one_way: bool,
    #[serde(default)]
    pub slope: SlopeKind,
    #[serde(default)]
    pub hazard: bool,
    #[serde(default)]
    pub trigger: bool,
    #[serde(default)]
    pub ladder: bool,
    #[serde(default)]
    pub ice: bool,
    /// Horizontal conveyor surface velocity in px/s (positive = right).
    #[serde(default)]
    pub conveyor: f32,
    /// Spring tile: bounces the player upward on landing (stage 24).
    #[serde(default)]
    pub spring: bool,
    /// Spring launch speed in px/s (stage 24).
    #[serde(default = "default_spring_power")]
    pub spring_power: f32,
    /// Water tile: buoyant slow-fall + hold-jump swim (stage 24).
    #[serde(default)]
    pub water: bool,
}

fn default_spring_power() -> f32 {
    520.0
}

impl Default for TileProperties {
    fn default() -> Self {
        Self {
            solid: false,
            one_way: false,
            slope: SlopeKind::None,
            hazard: false,
            trigger: false,
            ladder: false,
            ice: false,
            conveyor: 0.0,
            spring: false,
            spring_power: default_spring_power(),
            water: false,
        }
    }
}

impl TileProperties {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Overrides a tile id's collision/surface properties in a project. Tiles
/// without an entry use [`default_tile_properties`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TilePropertiesEntry {
    pub tile: u16,
    pub properties: TileProperties,
}

/// Palette defaults kept compatible with the stage-05 tile flags.
pub fn default_tile_properties(tile: u16) -> TileProperties {
    match tile {
        0 => TileProperties::default(),
        1 => TileProperties {
            solid: true,
            ..TileProperties::default()
        },
        2 => TileProperties {
            hazard: true,
            ..TileProperties::default()
        },
        3 => TileProperties {
            trigger: true,
            ..TileProperties::default()
        },
        4 => TileProperties {
            one_way: true,
            ..TileProperties::default()
        },
        _ => TileProperties {
            solid: true,
            ..TileProperties::default()
        },
    }
}

fn default_layer_opacity() -> f32 {
    1.0
}

fn default_parallax() -> f32 {
    1.0
}

fn is_one_f32(value: &f32) -> bool {
    *value == 1.0
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_no_autotile(value: &AutotileMode) -> bool {
    *value == AutotileMode::None
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileLayer {
    pub id: Id,
    pub name: String,
    pub kind: TileLayerKind,
    pub tile_size: u32,
    pub visible: bool,
    #[serde(default = "default_layer_opacity", skip_serializing_if = "is_one_f32")]
    pub opacity: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    #[serde(default = "default_parallax", skip_serializing_if = "is_one_f32")]
    pub parallax_x: f32,
    #[serde(default = "default_parallax", skip_serializing_if = "is_one_f32")]
    pub parallax_y: f32,
    #[serde(default, skip_serializing_if = "is_no_autotile")]
    pub autotile: AutotileMode,
    /// Chunks sorted canonically by `(y, x)`; empty chunks are never stored.
    pub chunks: Vec<TileChunk>,
}

impl TileLayer {
    pub fn new(id: Id, name: impl Into<String>, kind: TileLayerKind) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            tile_size: DEFAULT_TILE_SIZE,
            visible: true,
            opacity: 1.0,
            locked: false,
            parallax_x: 1.0,
            parallax_y: 1.0,
            autotile: AutotileMode::None,
            chunks: Vec::new(),
        }
    }

    /// Reads a tile at world tile coordinates (0 when empty).
    pub fn get_tile(&self, x: u32, y: u32) -> u16 {
        let cx = x / TILE_CHUNK_SIZE;
        let cy = y / TILE_CHUNK_SIZE;
        let lx = x % TILE_CHUNK_SIZE;
        let ly = y % TILE_CHUNK_SIZE;
        let Some(chunk) = self.chunks.iter().find(|c| c.x == cx && c.y == cy) else {
            return 0;
        };
        chunk
            .cells
            .iter()
            .find(|cell| cell.x == lx && cell.y == ly)
            .map_or(0, |cell| cell.tile)
    }

    /// Writes a tile at world tile coordinates; `tile == 0` clears the cell.
    /// Maintains canonical sorted chunks/cells and drops empty chunks.
    pub fn set_tile(&mut self, x: u32, y: u32, tile: u16) {
        let cx = x / TILE_CHUNK_SIZE;
        let cy = y / TILE_CHUNK_SIZE;
        let lx = x % TILE_CHUNK_SIZE;
        let ly = y % TILE_CHUNK_SIZE;

        if tile == 0 {
            if let Some(index) = self
                .chunks
                .iter()
                .position(|chunk| chunk.x == cx && chunk.y == cy)
            {
                let chunk = &mut self.chunks[index];
                chunk.cells.retain(|cell| !(cell.x == lx && cell.y == ly));
                if chunk.cells.is_empty() {
                    self.chunks.remove(index);
                }
            }
            return;
        }

        let chunk_index = match self
            .chunks
            .iter()
            .position(|chunk| chunk.x == cx && chunk.y == cy)
        {
            Some(index) => index,
            None => {
                let new_chunk = TileChunk {
                    x: cx,
                    y: cy,
                    cells: Vec::new(),
                };
                let insert_at = self
                    .chunks
                    .iter()
                    .position(|chunk| (chunk.y, chunk.x) > (cy, cx))
                    .unwrap_or(self.chunks.len());
                self.chunks.insert(insert_at, new_chunk);
                insert_at
            }
        };

        let chunk = &mut self.chunks[chunk_index];
        match chunk
            .cells
            .iter_mut()
            .find(|cell| cell.x == lx && cell.y == ly)
        {
            Some(cell) => cell.tile = tile,
            None => {
                let insert_at = chunk
                    .cells
                    .iter()
                    .position(|cell| (cell.y, cell.x) > (ly, lx))
                    .unwrap_or(chunk.cells.len());
                chunk
                    .cells
                    .insert(insert_at, TileCell { x: lx, y: ly, tile });
            }
        }
    }

    /// Iterates painted cells with world tile coordinates, in canonical order.
    pub fn iter_cells(&self) -> impl Iterator<Item = TileCell> + '_ {
        self.chunks.iter().flat_map(|chunk| {
            chunk.cells.iter().map(move |cell| TileCell {
                x: chunk.x * TILE_CHUNK_SIZE + cell.x,
                y: chunk.y * TILE_CHUNK_SIZE + cell.y,
                tile: cell.tile,
            })
        })
    }
}

/// Returns the 8-neighbour occupancy bitmask around (`x`, `y`) in a layer.
/// Bits: N=1, NE=2, E=4, SE=8, S=16, SW=32, W=64, NW=128.
pub fn neighbour_mask(layer: &TileLayer, x: u32, y: u32) -> u8 {
    const OFFSETS: [(i32, i32, u8); 8] = [
        (0, -1, 1),
        (1, -1, 2),
        (1, 0, 4),
        (1, 1, 8),
        (0, 1, 16),
        (-1, 1, 32),
        (-1, 0, 64),
        (-1, -1, 128),
    ];
    let mut mask = 0_u8;
    for (dx, dy, bit) in OFFSETS {
        let nx = i64::from(x) + i64::from(dx);
        let ny = i64::from(y) + i64::from(dy);
        if nx < 0 || ny < 0 {
            continue;
        }
        if layer.get_tile(nx as u32, ny as u32) != 0 {
            mask |= bit;
        }
    }
    mask
}

/// Reduces an 8-neighbour mask to the 47 distinct blob shapes: a corner bit
/// is only meaningful when both adjacent orthogonal neighbours are present
/// (otherwise the corner is an outer edge or an isolated tip and is dropped).
pub const fn blob47_reduce(mask: u8) -> u8 {
    let mut reduced = mask;
    let n = mask & 1 != 0;
    let e = mask & 4 != 0;
    let south = mask & 16 != 0;
    let w = mask & 64 != 0;
    if !(n && e) {
        reduced &= !2;
    }
    if !(e && south) {
        reduced &= !8;
    }
    if !(south && w) {
        reduced &= !32;
    }
    if !(w && n) {
        reduced &= !128;
    }
    reduced
}

/// Maps any of the 256 neighbour masks to one of 47 canonical blob variants.
/// The mapping is deterministic (sorted by reduced mask value).
pub const fn blob47_variant(mask: u8) -> u16 {
    let reduced = blob47_reduce(mask);
    let mut index = 0_u16;
    let mut candidate = 0_u16;
    while candidate < reduced as u16 {
        let c = candidate as u8;
        if blob47_reduce(c) == c {
            index += 1;
        }
        candidate += 1;
    }
    index
}

/// Autotile rule table: maps a neighbour mask to its variant index for the
/// selected layer mode. All 256 masks are covered deterministically.
pub const fn autotile_variant(mode: AutotileMode, mask: u8) -> u16 {
    match mode {
        AutotileMode::None => 0,
        AutotileMode::Full256 => mask as u16,
        AutotileMode::Blob47 => blob47_variant(mask),
    }
}

/// Full 256-entry Blob47 table shared with the editor's live preview.
pub fn blob47_table() -> Vec<u16> {
    (0u16..=255)
        .map(|mask| blob47_variant(mask as u8))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssetKind {
    Sprite,
    Tileset,
    Sound,
    Music,
    Font,
}

impl AssetKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sprite => "sprite",
            Self::Tileset => "tileset",
            Self::Sound => "sound",
            Self::Music => "music",
            Self::Font => "font",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: Id,
    pub name: String,
    pub kind: AssetKind,
    pub path: String,
    pub source: String,
    pub licence: String,
    /// Horizontal sprite-sheet frame count (1 = single frame, stage 07).
    #[serde(default = "default_asset_frames", skip_serializing_if = "is_one_frame")]
    pub frames: u32,
}

fn default_asset_frames() -> u32 {
    1
}

fn is_one_frame(frames: &u32) -> bool {
    *frames == 1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum VariableValue {
    Number(f32),
    Bool(bool),
    Text(String),
    #[serde(rename_all = "camelCase")]
    List(Vec<f32>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum VariableScope {
    Global,
    Scene { scene: Id },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Variable {
    pub id: Id,
    pub name: String,
    pub scope: VariableScope,
    pub value: VariableValue,
    /// Whether the value is saved between sessions (stage 18 save system).
    #[serde(default, skip_serializing_if = "is_false")]
    pub persistent: bool,
}

impl Variable {
    pub fn global(id: Id, name: impl Into<String>, value: VariableValue) -> Self {
        Self {
            id,
            name: name.into(),
            scope: VariableScope::Global,
            value,
            persistent: false,
        }
    }
}

/// Maximum script source size accepted into the IR (32 KiB). Keeps baked
/// projects and exported bundles bounded.
pub const MAX_SCRIPT_BYTES: usize = 32 * 1024;

/// Direct-code language for behaviour scripts (stage 19). `js` runs as-is;
/// `ts` accepts a typed subset that the compiler strips to JS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScriptLanguage {
    #[default]
    Js,
    Ts,
}

impl ScriptLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Js => "js",
            Self::Ts => "ts",
        }
    }
}

/// Optional code attached to a behaviour; coexists with its card list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BehaviourScript {
    #[serde(default)]
    pub language: ScriptLanguage,
    pub source: String,
}

impl BehaviourScript {
    pub fn js(source: impl Into<String>) -> Self {
        Self {
            language: ScriptLanguage::Js,
            source: source.into(),
        }
    }

    pub fn new(language: ScriptLanguage, source: impl Into<String>) -> Self {
        Self {
            language,
            source: source.into(),
        }
    }
}

/// Animation clip (stage 13): a frame list into a sprite-sheet asset plus
/// deterministic playback timing and frame events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum LoopMode {
    #[default]
    Loop,
    Once,
    PingPong,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameEvent {
    /// Position inside the animation's `frames` list (0-based).
    pub frame: u32,
    /// Event tag such as `footstep` or `sound:jump`.
    pub kind: String,
}

fn default_animation_fps() -> f32 {
    8.0
}

/// How animation frames are blended. Sprite animation in the runtime always
/// uses integer sheet frames (snappy, no ghosting); crossfade is intended for
/// UI widgets/menus which can fade between frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum AnimationBlend {
    #[default]
    Snap,
    Crossfade,
}

fn is_snap_blend(blend: &AnimationBlend) -> bool {
    *blend == AnimationBlend::Snap
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Animation {
    pub id: Id,
    pub name: String,
    /// Sprite/tileset asset whose sheet holds every frame.
    pub asset: Id,
    pub frames: Vec<u32>,
    #[serde(default = "default_animation_fps")]
    pub fps: f32,
    #[serde(default)]
    pub loop_mode: LoopMode,
    #[serde(default, skip_serializing_if = "is_snap_blend")]
    pub blend: AnimationBlend,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<FrameEvent>,
}

/// Condition catalogue shared with behaviour cards (docs/14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AnimationCondition {
    Grounded,
    Airborne,
    Moving,
    Idle,
    Jumping,
    Falling,
    Always,
    KeyDown { action: String },
    OnEvent { tag: String },
}

/// One entry of the shared condition catalogue (docs/14). State-machine
/// transitions and behaviour sentence cards use the same ids/labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionCatalogueEntry {
    pub id: String,
    pub label_fa: String,
    pub label_en: String,
}

/// Single source of truth for conditions shared by animation state machines
/// and behaviour cards (docs/14).
pub fn condition_catalogue() -> Vec<ConditionCatalogueEntry> {
    vec![
        ConditionCatalogueEntry {
            id: "grounded".into(),
            label_fa: "روی زمین".into(),
            label_en: "Grounded".into(),
        },
        ConditionCatalogueEntry {
            id: "airborne".into(),
            label_fa: "توی هوا".into(),
            label_en: "Airborne".into(),
        },
        ConditionCatalogueEntry {
            id: "moving".into(),
            label_fa: "در حال دویدن".into(),
            label_en: "Moving".into(),
        },
        ConditionCatalogueEntry {
            id: "idle".into(),
            label_fa: "ایستاده".into(),
            label_en: "Idle".into(),
        },
        ConditionCatalogueEntry {
            id: "jumping".into(),
            label_fa: "در حال پرش".into(),
            label_en: "Jumping".into(),
        },
        ConditionCatalogueEntry {
            id: "falling".into(),
            label_fa: "در حال افتادن".into(),
            label_en: "Falling".into(),
        },
        ConditionCatalogueEntry {
            id: "always".into(),
            label_fa: "همیشه".into(),
            label_en: "Always".into(),
        },
        ConditionCatalogueEntry {
            id: "keyDown".into(),
            label_fa: "کلید فشار داده شد".into(),
            label_en: "Key pressed".into(),
        },
        ConditionCatalogueEntry {
            id: "onEvent".into(),
            label_fa: "رخداد قاب".into(),
            label_en: "Frame event".into(),
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimTransition {
    pub to: String,
    pub condition: AnimationCondition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimState {
    pub name: String,
    pub animation: Id,
    #[serde(default)]
    pub transitions: Vec<AnimTransition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateMachine {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub owner: Option<Id>,
    pub initial: String,
    pub states: Vec<AnimState>,
}

/// Anchor point inside the 960x540 logical UI frame (stage 17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiAnchor {
    #[default]
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiWidgetKind {
    #[default]
    Text,
    Button,
    Bar,
    Image,
    Joystick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiStyle {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

/// Dynamic value bound into a widget; evaluated deterministically in Rust.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum UiBinding {
    Variable { variable: Id },
    Hearts,
    Timer,
}

/// Widget action routed through the runtime/UI shell (stage 17).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum UiAction {
    #[default]
    None,
    StartGame,
    Pause,
    Resume,
    Restart,
    Win,
    ChangeScene {
        scene: Id,
    },
    OpenScreen {
        screen: Id,
    },
    CloseScreen,
    ToggleLanguage,
    VolumeUp,
    VolumeDown,
    /// Grid puzzle: undo the last move (stage 22).
    Undo,
    /// Grid puzzle: advance to the next level scene (stage 22).
    NextLevel,
    /// Level select: switch to a scene and start playing it (stage 22).
    StartScene {
        scene: Id,
    },
}

fn default_ui_font_size() -> f32 {
    16.0
}

fn default_true_ui() -> bool {
    true
}

/// One widget in a UI screen's flat tree (anchors + safe-area aware).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiWidget {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub kind: UiWidgetKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub anchor: UiAnchor,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<UiBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Id>,
    #[serde(default)]
    pub action: UiAction,
    #[serde(default)]
    pub style: UiStyle,
    #[serde(default = "default_ui_font_size")]
    pub font_size: f32,
    #[serde(default = "default_true_ui")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_value: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiScreenKind {
    #[default]
    Hud,
    MainMenu,
    Pause,
    Win,
    Lose,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiScreen {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub kind: UiScreenKind,
    #[serde(default)]
    pub widgets: Vec<UiWidget>,
}

impl UiScreen {
    pub fn new(id: Id, name: impl Into<String>, kind: UiScreenKind) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            widgets: Vec::new(),
        }
    }
}

/// Card-based behaviour graph (docs/14): reads as «وقتی … آن‌وقت …».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Behaviour {
    pub id: Id,
    pub name: String,
    /// `None` = global rules (any entity), `Some(entity)` = attached to entity.
    pub owner: Option<Id>,
    pub cards: Vec<BehaviourCard>,
    /// Optional direct-code script that coexists with the cards (stage 19).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<BehaviourScript>,
}

impl Behaviour {
    pub fn new(id: Id, name: impl Into<String>, owner: Option<Id>) -> Self {
        Self {
            id,
            name: name.into(),
            owner,
            cards: Vec::new(),
            script: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BehaviourCard {
    pub trigger: BehaviourTrigger,
    pub action: BehaviourAction,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BehaviourTrigger {
    OnStart,
    OnUpdate,
    OnKeyPressed {
        action: String,
    },
    OnCollide {
        tag: String,
    },
    OnTriggerEnter {
        tag: String,
    },
    OnTriggerExit {
        tag: String,
    },
    OnCollect,
    OnHealthZero,
    OnVariableChanged {
        variable: Id,
    },
    OnTimer {
        seconds: f32,
    },
    OnEvent {
        name: String,
    },
    /// Grid puzzle: a block just landed on a target cell (stage 22).
    OnBlockOnTarget,
}

impl BehaviourTrigger {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::OnStart => "onStart",
            Self::OnUpdate => "onUpdate",
            Self::OnKeyPressed { .. } => "onKeyPressed",
            Self::OnCollide { .. } => "onCollide",
            Self::OnTriggerEnter { .. } => "onTriggerEnter",
            Self::OnTriggerExit { .. } => "onTriggerExit",
            Self::OnCollect => "onCollect",
            Self::OnHealthZero => "onHealthZero",
            Self::OnVariableChanged { .. } => "onVariableChanged",
            Self::OnTimer { .. } => "onTimer",
            Self::OnEvent { .. } => "onEvent",
            Self::OnBlockOnTarget => "onBlockOnTarget",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VariableOp {
    #[default]
    Set,
    Add,
    Sub,
    Mul,
    Div,
    Random,
}

impl VariableOp {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::Div => "div",
            Self::Random => "random",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BehaviourAction {
    MoveWithKeys {
        speed: f32,
    },
    Jump {
        power: f32,
    },
    AddToVariable {
        variable: Id,
        amount: f32,
    },
    TakeDamage {
        amount: f32,
    },
    ChangeScene {
        scene: Id,
    },
    ReachGoal,
    PlaySound {
        clip: String,
        volume: f32,
    },
    StopSound {
        clip: String,
    },
    PlayMusic {
        clip: String,
        crossfade: f32,
    },
    ChangeVariable {
        variable: Id,
        op: VariableOp,
        value: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value_max: Option<f32>,
    },
    Wait {
        seconds: f32,
    },
    TweenTo {
        x: f32,
        y: f32,
        duration: f32,
    },
    Spawn {
        entity: Id,
        x: f32,
        y: f32,
        spread: f32,
    },
    BroadcastEvent {
        name: String,
    },
    DestroySelf,
    Patrol {
        speed: f32,
    },
    CameraShake {
        strength: f32,
        duration: f32,
    },
    CameraPan {
        x: f32,
        y: f32,
        duration: f32,
    },
    CameraZoom {
        zoom: f32,
        duration: f32,
    },
    CameraFollow {
        target: String,
    },
    /// Top-down enemy AI: steer toward the player at `speed` (stage 20).
    ChasePlayer {
        speed: f32,
    },
    /// Top-down enemy AI: wander in deterministic 8-dir cycles (stage 20).
    Wander {
        speed: f32,
    },
    /// Top-down enemy AI: launch `entity` toward the player at `speed`.
    ShootAtPlayer {
        entity: Id,
        speed: f32,
    },
    /// Door/portal transition gated on a numeric variable (keys/quest).
    ChangeSceneIf {
        scene: Id,
        variable: Id,
        at_least: f32,
        consume: bool,
    },
    /// Stage 26: burst pooled particles at the owner entity.
    Burst {
        preset: ParticlePreset,
        count: u32,
        speed: f32,
        lifetime: f32,
    },
    /// Stage 26 juice: freeze gameplay ticks briefly (deterministic).
    HitStop {
        ticks: u32,
    },
    /// Stage 26 juice: flash entity with a colour for a few ticks.
    Flash {
        color: String,
        duration_ticks: u32,
    },
    /// Stage 26 juice: squash/stretch the entity scale and settle back.
    Squash {
        amount: f32,
        duration_ticks: u32,
    },
    /// Stage 26 juice: tween entity transform scale to a target.
    TweenScale {
        scale_x: f32,
        scale_y: f32,
        duration: f32,
    },
    /// Stage 26 juice: tween sprite opacity/fade to a target.
    TweenOpacity {
        opacity: f32,
        duration: f32,
    },
}

impl BehaviourAction {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::MoveWithKeys { .. } => "moveWithKeys",
            Self::Jump { .. } => "jump",
            Self::AddToVariable { .. } => "addToVariable",
            Self::TakeDamage { .. } => "takeDamage",
            Self::ChangeScene { .. } => "changeScene",
            Self::ReachGoal => "reachGoal",
            Self::PlaySound { .. } => "playSound",
            Self::StopSound { .. } => "stopSound",
            Self::PlayMusic { .. } => "playMusic",
            Self::ChangeVariable { .. } => "changeVariable",
            Self::Wait { .. } => "wait",
            Self::TweenTo { .. } => "tweenTo",
            Self::Spawn { .. } => "spawn",
            Self::BroadcastEvent { .. } => "broadcastEvent",
            Self::DestroySelf => "destroySelf",
            Self::Patrol { .. } => "patrol",
            Self::CameraShake { .. } => "cameraShake",
            Self::CameraPan { .. } => "cameraPan",
            Self::CameraZoom { .. } => "cameraZoom",
            Self::CameraFollow { .. } => "cameraFollow",
            Self::ChasePlayer { .. } => "chasePlayer",
            Self::Wander { .. } => "wander",
            Self::ShootAtPlayer { .. } => "shootAtPlayer",
            Self::ChangeSceneIf { .. } => "changeSceneIf",
            Self::Burst { .. } => "burst",
            Self::HitStop { .. } => "hitStop",
            Self::Flash { .. } => "flash",
            Self::Squash { .. } => "squash",
            Self::TweenScale { .. } => "tweenScale",
            Self::TweenOpacity { .. } => "tweenOpacity",
        }
    }
}

/// Localization string table entry (stage 45): stable key + fa/en columns.
/// Empty one side is allowed so the editor can warn about missing translations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocaleEntry {
    pub key: String,
    #[serde(default)]
    pub fa: String,
    #[serde(default)]
    pub en: String,
}

pub const MAX_LOCALE_ENTRIES: usize = 500;
pub const MAX_LOCALE_KEY_CHARS: usize = 64;
pub const MAX_LOCALE_TEXT_CHARS: usize = 500;
