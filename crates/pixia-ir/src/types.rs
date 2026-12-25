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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformerMotor {
    pub move_speed: f32,
    pub jump_power: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub max_fall: f32,
}

impl Default for PlatformerMotor {
    fn default() -> Self {
        Self {
            move_speed: 180.0,
            jump_power: 420.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
            max_fall: 900.0,
        }
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentKind {
    Transform,
    Sprite,
    Body,
    PlatformerMotor,
    Health,
    Damage,
    Collectible,
    Tag,
}

impl ComponentKind {
    pub const ALL: [Self; 8] = [
        Self::Transform,
        Self::Sprite,
        Self::Body,
        Self::PlatformerMotor,
        Self::Health,
        Self::Damage,
        Self::Collectible,
        Self::Tag,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transform => "transform",
            Self::Sprite => "sprite",
            Self::Body => "body",
            Self::PlatformerMotor => "platformerMotor",
            Self::Health => "health",
            Self::Damage => "damage",
            Self::Collectible => "collectible",
            Self::Tag => "tag",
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
    Health(Health),
    Damage(Damage),
    Collectible(Collectible),
    Tag(Tag),
}

impl Component {
    pub fn kind(&self) -> ComponentKind {
        match self {
            Self::Transform(_) => ComponentKind::Transform,
            Self::Sprite(_) => ComponentKind::Sprite,
            Self::Body(_) => ComponentKind::Body,
            Self::PlatformerMotor(_) => ComponentKind::PlatformerMotor,
            Self::Health(_) => ComponentKind::Health,
            Self::Damage(_) => ComponentKind::Damage,
            Self::Collectible(_) => ComponentKind::Collectible,
            Self::Tag(_) => ComponentKind::Tag,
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
                _ => Err(unknown()),
            },
            Self::PlatformerMotor(c) => match field {
                "moveSpeed" => Ok(Number(c.move_speed)),
                "jumpPower" => Ok(Number(c.jump_power)),
                "coyoteTime" => Ok(Number(c.coyote_time)),
                "jumpBuffer" => Ok(Number(c.jump_buffer)),
                "maxFall" => Ok(Number(c.max_fall)),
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
            Self::Tag(_) => Err(unknown()),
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
            Self::Tag(_) => {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: Id,
    pub name: String,
    pub size: Size,
    pub background: Option<String>,
    pub entities: Vec<Entity>,
}

impl Scene {
    pub fn new(id: Id, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            size: Size::default(),
            background: None,
            entities: Vec::new(),
        }
    }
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum VariableValue {
    Number(f32),
    Bool(bool),
    Text(String),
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
}

impl Variable {
    pub fn global(id: Id, name: impl Into<String>, value: VariableValue) -> Self {
        Self {
            id,
            name: name.into(),
            scope: VariableScope::Global,
            value,
        }
    }
}
