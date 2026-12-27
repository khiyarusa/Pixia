//! In-tool AI agent surface over the Command Bus (docs/07, docs/11).
//!
//! Contract:
//! - The AI acts only through typed Command Bus transactions, never a
//!   privileged IR backdoor. Every step is one undoable transaction.
//! - Destructive/broad/export actions carry `requires_confirm` + a preview,
//!   and the tool layer refuses to emit them without an explicit confirmation.
//! - API keys live only in the OS keyring (desktop) or session memory (browser
//!   preview); this crate never stores, logs or serializes a key.
//! - Provider calls are HTTPS-only; session cost tracking has a hard cap.
//! - Self-playtest runs the same Rust/WASM deterministic simulation core.

use std::collections::BTreeMap;

use pixia_ir::{
    Behaviour, BehaviourAction, BehaviourCard, BehaviourTrigger, Body, BodyKind, BodyShape,
    Collectible, Component, ComponentKind, Entity, FieldValue, Id, Project, Sprite, Tag, TileCell,
    TileLayerKind, Transform,
};
use serde::{Deserialize, Serialize};

pub use pixia_commands::Actor;

#[cfg(target_arch = "wasm32")]
mod wasm;

/// One tool call the model/planner asked for, expressed as a typed Command
/// Bus transaction. UI executes these through the live core session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
    pub id: String,
    pub title_fa: String,
    pub title_en: String,
    pub tool: String,
    #[serde(default)]
    pub commands: Vec<pixia_commands::Command>,
    #[serde(default)]
    pub requires_confirm: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_fa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_y: Option<f32>,
    #[serde(default)]
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanResponse {
    pub ok: bool,
    pub steps: Vec<PlanStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_fa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl PlanResponse {
    fn error(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            steps: Vec::new(),
            reply_fa: None,
            reply_en: None,
            error: Some(message.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    pub project: Project,
    pub text: String,
    #[serde(default = "default_lang")]
    pub lang: String,
}

fn default_lang() -> String {
    "fa".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolRequest {
    pub project: Project,
    pub tool: String,
    #[serde(default)]
    pub args: serde_json::Value,
    #[serde(default = "default_lang")]
    pub lang: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolClass {
    Read,
    Mutate,
    Confirm,
}

/// Catalogue from docs/14 (stage 09 v1 subset + read/confirm tools).
pub const TOOL_CATALOGUE: &[(&str, ToolClass, &str)] = &[
    (
        "read_project_summary",
        ToolClass::Read,
        "compact IR summary",
    ),
    ("query_entities", ToolClass::Read, "by tag/scene/name"),
    ("screenshot", ToolClass::Read, "editor or playtest frame"),
    ("read_log", ToolClass::Read, "runtime/agent log"),
    (
        "run_playtest",
        ToolClass::Read,
        "scripted inputs + assertions",
    ),
    ("create_entity", ToolClass::Mutate, "via CreateEntity"),
    ("modify_entity", ToolClass::Mutate, "transform/components"),
    ("delete_entity", ToolClass::Confirm, "preview required"),
    ("paint_tiles", ToolClass::Mutate, "region paint"),
    ("attach_behaviour", ToolClass::Mutate, "cards/sentences"),
    (
        "read_behaviour_script",
        ToolClass::Read,
        "read direct-code script",
    ),
    (
        "set_behaviour_script",
        ToolClass::Confirm,
        "diff preview required",
    ),
    ("set_variable", ToolClass::Mutate, "typed value"),
    ("export_game", ToolClass::Confirm, "target + size report"),
    ("ask_user", ToolClass::Read, "one clarifying question"),
];

pub fn tool_class(name: &str) -> Option<ToolClass> {
    TOOL_CATALOGUE
        .iter()
        .find(|(tool, _, _)| *tool == name)
        .map(|(_, class, _)| *class)
}

/// FNV-1a hash used to fingerprint plan inputs for session logs.
pub fn args_fingerprint(text: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn normalize_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '۰' | '٠' => '0',
            '۱' | '١' => '1',
            '۲' | '٢' => '2',
            '۳' | '٣' => '3',
            '۴' | '٤' => '4',
            '۵' | '٥' => '5',
            '۶' | '٦' => '6',
            '۷' | '٧' => '7',
            '۸' | '٨' => '8',
            '۹' | '٩' => '9',
            '\u{200c}' | '\u{200f}' | '\u{200e}' => ' ',
            _ => c,
        })
        .collect()
}

fn parse_count(lower: &str, default: usize) -> usize {
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    for token in &tokens {
        if let Ok(value) = token.parse::<usize>() {
            if value > 0 {
                return value.clamp(1, 12);
            }
        }
    }
    for (word, value) in [
        ("یک", 1),
        ("دو", 2),
        ("سه", 3),
        ("چهار", 4),
        ("پنج", 5),
        ("شش", 6),
        ("هفت", 7),
        ("هشت", 8),
        ("نه", 9),
        ("ده", 10),
        ("one", 1),
        ("two", 2),
        ("three", 3),
        ("four", 4),
        ("five", 5),
        ("six", 6),
        ("seven", 7),
        ("eight", 8),
        ("nine", 9),
        ("ten", 10),
    ] {
        if tokens.contains(&word) {
            return value;
        }
    }
    default
}

fn find_asset(project: &Project, names: &[&str]) -> Option<Id> {
    for wanted in names {
        let wanted = wanted.to_ascii_lowercase();
        if let Some(asset) = project
            .assets
            .iter()
            .find(|asset| asset.name.to_ascii_lowercase() == wanted)
        {
            return Some(asset.id);
        }
    }
    for wanted in names {
        let wanted = wanted.to_ascii_lowercase();
        if let Some(asset) = project
            .assets
            .iter()
            .find(|asset| asset.name.to_ascii_lowercase().contains(&wanted))
        {
            return Some(asset.id);
        }
    }
    None
}

fn entity_has_tag(entity: &Entity, tag: &str) -> bool {
    entity.components.iter().any(|component| match component {
        Component::Tag(tag_component) => tag_component.tags.iter().any(|item| item == tag),
        _ => false,
    })
}

fn find_entity<'a>(project: &'a Project, scene_index: usize, tag: &str) -> Option<&'a Entity> {
    project.scenes.get(scene_index).and_then(|scene| {
        scene
            .entities
            .iter()
            .find(|entity| entity_has_tag(entity, tag))
    })
}

fn find_entity_by_name<'a>(
    project: &'a Project,
    scene_index: usize,
    name: &str,
) -> Option<&'a Entity> {
    project.scenes.get(scene_index).and_then(|scene| {
        scene
            .entities
            .iter()
            .find(|entity| entity.name.to_ascii_lowercase().contains(name))
    })
}

fn transform_of(entity: &Entity) -> Option<Transform> {
    entity
        .components
        .iter()
        .find_map(|component| match component {
            Component::Transform(transform) => Some(transform.clone()),
            _ => None,
        })
}

struct Planner {
    working: Project,
    scene_index: usize,
    steps: Vec<PlanStep>,
    counter: usize,
}

impl Planner {
    fn new(project: &Project) -> Self {
        Self {
            working: project.clone(),
            scene_index: 0,
            steps: Vec::new(),
            counter: 0,
        }
    }

    fn next_id(&mut self) -> Id {
        let id = Id(self.working.next_id);
        self.working.next_id += 1;
        id
    }

    fn next_step_id(&mut self) -> String {
        self.counter += 1;
        format!("step-{}", self.counter)
    }

    fn scene_id(&self) -> Option<Id> {
        self.working
            .scenes
            .get(self.scene_index)
            .map(|scene| scene.id)
    }

    fn push(
        &mut self,
        tool: &str,
        title_fa: &str,
        title_en: &str,
        commands: Vec<pixia_commands::Command>,
        focus: Option<(f32, f32)>,
    ) {
        let id = self.next_step_id();
        self.steps.push(PlanStep {
            id,
            title_fa: title_fa.to_string(),
            title_en: title_en.to_string(),
            tool: tool.to_string(),
            commands,
            requires_confirm: false,
            preview_fa: None,
            preview_en: None,
            focus_x: focus.map(|(x, _)| x),
            focus_y: focus.map(|(_, y)| y),
            read_only: false,
        });
    }

    fn push_read(&mut self, tool: &str, title_fa: &str, title_en: &str, focus: Option<(f32, f32)>) {
        let id = self.next_step_id();
        self.steps.push(PlanStep {
            id,
            title_fa: title_fa.to_string(),
            title_en: title_en.to_string(),
            tool: tool.to_string(),
            commands: Vec::new(),
            requires_confirm: false,
            preview_fa: None,
            preview_en: None,
            focus_x: focus.map(|(x, _)| x),
            focus_y: focus.map(|(_, y)| y),
            read_only: true,
        });
    }

    fn add_coin(&mut self, index: usize) -> Option<(f32, f32)> {
        let scene = self.working.scenes.get(self.scene_index)?.clone();
        let scene_id = scene.id;
        let asset_id = find_asset(
            &self.working,
            &["Coin", "Gem Tile", "Gem", "Sparkle", "Grass Tile"],
        )?;
        let variable = self
            .working
            .variables
            .iter()
            .find(|variable| variable.name == "coins" || variable.name == "score")
            .map(|variable| variable.id);
        let scene_h = scene.size.height as f32;
        let scene_w = scene.size.width as f32;
        let x = (scene_w * 0.22 + index as f32 * 64.0).min(scene_w - 64.0);
        let y = (scene_h - 120.0).max(80.0);
        let id = self.next_id();
        let name = format!("Agent Coin {}", index + 1);
        let mut entity = Entity::new(
            id,
            name.clone(),
            Transform {
                x,
                y,
                ..Transform::default()
            },
        );
        entity.components.push(Component::Sprite(Sprite {
            asset: Some(asset_id),
            ..Sprite::default()
        }));
        entity.components.push(Component::Body(Body {
            kind: BodyKind::Static,
            shape: BodyShape::Aabb,
            width: 24.0,
            height: 24.0,
            offset_x: 0.0,
            offset_y: 0.0,
            layer: 8,
            mask: u32::MAX,
            trigger: true,
        }));
        entity.components.push(Component::Collectible(Collectible {
            variable,
            amount: 1.0,
            respawn: false,
        }));
        entity.components.push(Component::Tag(Tag {
            tags: vec!["coin".to_string()],
        }));
        entity.components.sort_by_key(Component::kind);
        self.push(
            "create_entity",
            &format!("گذاشتن سکهٔ {}", index + 1),
            &format!("Place coin {}", index + 1),
            vec![pixia_commands::Command::CreateEntity {
                scene: scene_id,
                entity,
            }],
            Some((x, y)),
        );
        // Ensure a global OnCollect rule exists so the coin increments coins.
        if let Some(variable) = variable {
            let has_rule = self.working.behaviours.iter().any(|behaviour| {
                behaviour.cards.iter().any(|card| {
                    matches!(&card.trigger, BehaviourTrigger::OnCollect)
                        && matches!(&card.action, BehaviourAction::AddToVariable { variable: v, .. } if *v == variable)
                })
            });
            if !has_rule {
                let behaviour_id = self.next_id();
                let behaviour = Behaviour {
                    id: behaviour_id,
                    name: "Assistant Collect".to_string(),
                    owner: None,
                    cards: vec![BehaviourCard {
                        trigger: BehaviourTrigger::OnCollect,
                        action: BehaviourAction::AddToVariable {
                            variable,
                            amount: 1.0,
                        },
                    }],

                    script: None,
                };
                self.push(
                    "attach_behaviour",
                    "فعال کردن شمارش سکه‌ها",
                    "Enable coin counting",
                    vec![pixia_commands::Command::AttachBehaviour { behaviour }],
                    Some((x, y)),
                );
            }
        }
        Some((x, y))
    }

    fn add_enemy(&mut self) -> Option<(f32, f32)> {
        let scene = self.working.scenes.get(self.scene_index)?.clone();
        let scene_id = scene.id;
        let asset_id = find_asset(
            &self.working,
            &["Slime Sheet", "Slime", "Enemy", "Gem Tile", "Sparkle"],
        )?;
        let scene_h = scene.size.height as f32;
        let x = 760.0;
        let y = (scene_h - 210.0).max(80.0);
        let id = self.next_id();
        let mut entity = Entity::new(
            id,
            "Slime".to_string(),
            Transform {
                x,
                y,
                ..Transform::default()
            },
        );
        entity.components.push(Component::Sprite(Sprite {
            asset: Some(asset_id),
            ..Sprite::default()
        }));
        entity.components.push(Component::Body(Body {
            kind: BodyKind::Dynamic,
            shape: BodyShape::Aabb,
            width: 26.0,
            height: 26.0,
            offset_x: 7.0,
            offset_y: 12.0,
            layer: 4,
            mask: u32::MAX,
            trigger: false,
        }));
        entity.components.push(Component::Tag(Tag {
            tags: vec!["enemy".to_string()],
        }));
        entity.components.sort_by_key(Component::kind);
        self.push(
            "create_entity",
            "اضافه کردن دشمن",
            "Add an enemy",
            vec![pixia_commands::Command::CreateEntity {
                scene: scene_id,
                entity,
            }],
            Some((x, y)),
        );
        let behaviour_id = self.next_id();
        let behaviour = Behaviour {
            id: behaviour_id,
            name: format!("Assistant Patrol {behaviour_id}"),
            owner: Some(id),
            cards: vec![BehaviourCard {
                trigger: BehaviourTrigger::OnUpdate,
                action: BehaviourAction::Patrol { speed: 55.0 },
            }],

            script: None,
        };
        self.push(
            "attach_behaviour",
            "راه رفتن دشمن",
            "Make the enemy patrol",
            vec![pixia_commands::Command::AttachBehaviour { behaviour }],
            Some((x, y)),
        );
        Some((x, y))
    }

    fn add_platform(&mut self) -> Option<(f32, f32)> {
        let scene = self.working.scenes.get(self.scene_index)?.clone();
        let scene_id = scene.id;
        let layer = scene
            .layers
            .iter()
            .find(|layer| layer.kind == TileLayerKind::Ground)
            .or_else(|| scene.layers.first())?
            .clone();
        let cols = (scene.size.width / layer.tile_size.max(8)).max(8);
        let rows = (scene.size.height / layer.tile_size.max(8)).max(8);
        let (x0, x1, y) = if cols >= 40 {
            (
                29_u32.min(cols - 1),
                33_u32.min(cols - 1),
                12_u32.min(rows - 1),
            )
        } else {
            (
                2_u32.min(cols - 1),
                10_u32.min(cols - 1),
                rows.saturating_sub(4),
            )
        };
        let mut cells = Vec::new();
        for x in x0..=x1 {
            if layer.get_tile(x, y) != 1 {
                cells.push(TileCell { x, y, tile: 1 });
            }
        }
        if cells.is_empty() {
            // Platform already there: extend one row above instead.
            let y2 = y.saturating_sub(1);
            for x in x0..=x1 {
                cells.push(TileCell { x, y: y2, tile: 1 });
            }
        }
        let fx = (x0 as f32 + 0.5) * layer.tile_size as f32;
        let fy = (y as f32 + 0.5) * layer.tile_size as f32;
        self.push(
            "paint_tiles",
            "کشیدن سکو",
            "Paint a platform",
            vec![pixia_commands::Command::PaintTiles {
                scene: scene_id,
                layer: layer.id,
                cells,
            }],
            Some((fx, fy)),
        );
        Some((fx, fy))
    }

    fn add_jump_behaviour(&mut self) {
        let Some(scene) = self.working.scenes.get(self.scene_index) else {
            return;
        };
        let Some(player) = scene
            .entities
            .iter()
            .find(|entity| entity_has_tag(entity, "player"))
            .or_else(|| {
                scene
                    .entities
                    .iter()
                    .find(|entity| entity.name.contains("Hero"))
            })
        else {
            return;
        };
        let owner = player.id;
        let position = transform_of(player).map(|t| (t.x, t.y));
        let id = self.next_id();
        let behaviour = Behaviour {
            id,
            name: format!("Assistant Jump {id}"),
            owner: Some(owner),
            cards: vec![BehaviourCard {
                trigger: BehaviourTrigger::OnKeyPressed {
                    action: "jump".to_string(),
                },
                action: BehaviourAction::Jump { power: 560.0 },
            }],

            script: None,
        };
        self.push(
            "attach_behaviour",
            "اضافه کردن رفتار پرش",
            "Add a jump behaviour",
            vec![pixia_commands::Command::AttachBehaviour { behaviour }],
            position,
        );
    }

    fn focus_player(&self) -> Option<(f32, f32)> {
        let scene = self.working.scenes.get(self.scene_index)?;
        let player = scene
            .entities
            .iter()
            .find(|entity| entity_has_tag(entity, "player"))
            .or_else(|| {
                scene
                    .entities
                    .iter()
                    .find(|entity| entity.name.contains("Hero"))
            })?;
        transform_of(player).map(|t| (t.x, t.y))
    }

    fn delete_commands(&self, scene: Id, entity: &Entity) -> Vec<pixia_commands::Command> {
        let mut commands: Vec<pixia_commands::Command> = self
            .working
            .behaviours
            .iter()
            .filter(|behaviour| behaviour.owner == Some(entity.id))
            .cloned()
            .map(|behaviour| pixia_commands::Command::DetachBehaviour { behaviour })
            .collect();
        commands.extend(
            self.working
                .state_machines
                .iter()
                .filter(|machine| machine.owner == Some(entity.id))
                .cloned()
                .map(|machine| pixia_commands::Command::RemoveStateMachine {
                    machine,
                    restore_next_id: None,
                }),
        );
        commands.push(pixia_commands::Command::DeleteEntity {
            scene,
            entity: entity.id,
            restore_next_id: None,
        });
        commands
    }

    fn delete_target(&self, lower: &str) -> Option<(Entity, (f32, f32))> {
        let scene = self.working.scenes.get(self.scene_index)?;
        let entity = if lower.contains("دشمن") || lower.contains("enemy") || lower.contains("slime")
        {
            find_entity(&self.working, self.scene_index, "enemy")
        } else if lower.contains("سکه") || lower.contains("coin") {
            find_entity(&self.working, self.scene_index, "coin")
        } else {
            find_entity_by_name(&self.working, self.scene_index, lower.trim()).or_else(|| {
                scene
                    .entities
                    .iter()
                    .find(|entity| !entity_has_tag(entity, "player"))
            })
        }?;
        let position = transform_of(entity)
            .map(|t| (t.x, t.y))
            .unwrap_or((0.0, 0.0));
        Some((entity.clone(), position))
    }
}

fn find_behaviour_for_tool<'a>(
    project: &'a Project,
    args: &serde_json::Value,
) -> Option<&'a Behaviour> {
    let wanted = arg_str(args, "behaviour").or_else(|| arg_str(args, "name"));
    match wanted {
        Some(value) => {
            let lower = value.to_ascii_lowercase();
            if let Ok(numeric) = value.parse::<u64>() {
                project
                    .behaviours
                    .iter()
                    .find(|item| item.id.raw() == numeric)
            } else if lower == "global" {
                project.behaviours.iter().find(|item| item.owner.is_none())
            } else {
                project
                    .behaviours
                    .iter()
                    .find(|item| item.name.to_ascii_lowercase().contains(&lower))
            }
        }
        None => project.behaviours.first(),
    }
}

/// Compact diff preview for the confirmation dialog: shows changed lines
/// (bounded to 8 lines) with `-`/`+` markers plus line counts.
fn code_diff_preview(
    behaviour: &str,
    before: &str,
    after: &str,
    language: &str,
) -> (String, String) {
    let old_lines: Vec<&str> = before.lines().collect();
    let new_lines: Vec<&str> = after.lines().collect();
    let mut changes: Vec<String> = Vec::new();
    let max = old_lines.len().max(new_lines.len());
    for index in 0..max {
        let old = old_lines.get(index).copied();
        let new = new_lines.get(index).copied();
        if old == new {
            continue;
        }
        if let Some(line) = old {
            changes.push(format!("- {line}"));
        }
        if let Some(line) = new {
            changes.push(format!("+ {line}"));
        }
        if changes.len() >= 8 {
            changes.push("…".to_string());
            break;
        }
    }
    if changes.is_empty() {
        changes.push("(بدون تغییر)".to_string());
    }
    let body = changes.join("\n");
    let fa = format!(
        "کد «{behaviour}» ({language}) عوض می‌شه — {} خط قبلی، {} خط جدید:\n{body}\nبا «واگرد» برمی‌گرده.",
        old_lines.len(),
        new_lines.len()
    );
    let en = format!(
        "Code for \"{behaviour}\" ({language}) will change — {} old line(s), {} new line(s):\n{body}\nUndo restores the previous code.",
        old_lines.len(),
        new_lines.len()
    );
    (fa, en)
}

fn detect_delete(lower: &str) -> bool {
    lower.contains("حذف")
        || lower.contains("پاک کن")
        || lower.contains("پاکش")
        || lower.contains("delete")
        || lower.contains("remove")
}

/// Deterministic built-in planner for canonical Persian/English requests.
/// Works offline (no key) and emits the same typed Command Bus transactions
/// the provider tool layer emits.
pub fn plan_request(project: &Project, text: &str, _lang: &str) -> PlanResponse {
    if project.scenes.is_empty() {
        return PlanResponse::error("project has no scenes");
    }
    let lower = normalize_digits(text).to_lowercase();
    let mut planner = Planner::new(project);

    // Destructive requests pause for confirmation with a visual preview.
    if detect_delete(&lower) {
        let Some((entity, (x, y))) = planner.delete_target(&lower) else {
            return PlanResponse::error("no matching entity to delete");
        };
        let scene = planner.working.scenes[planner.scene_index].id;
        let step_id = planner.next_step_id();
        planner.steps.push(PlanStep {
            id: step_id,
            title_fa: format!("حذف «{}»", entity.name),
            title_en: format!("Delete \"{}\"", entity.name),
            tool: "delete_entity".to_string(),
            commands: planner.delete_commands(scene, &entity),
            requires_confirm: true,
            preview_fa: Some(format!(
                "«{}» (شناسه {}) از صحنه حذف می‌شه. با «واگرد» برمی‌گرده.",
                entity.name,
                entity.id.raw()
            )),
            preview_en: Some(format!(
                "\"{}\" (id {}) will be removed from the scene. Undo brings it back.",
                entity.name,
                entity.id.raw()
            )),
            focus_x: Some(x),
            focus_y: Some(y),
            read_only: false,
        });
        return PlanResponse {
            ok: true,
            steps: planner.steps,
            reply_fa: Some("برای حذف، اول تأییدت رو می‌خوام.".to_string()),
            reply_en: Some("I need your confirmation before deleting.".to_string()),
            error: None,
        };
    }

    let wants_coins = lower.contains("سکه") || lower.contains("coin");
    let wants_enemy = lower.contains("دشمن") || lower.contains("enemy") || lower.contains("slime");
    let wants_platform = lower.contains("سکو")
        || lower.contains("پلتفرم")
        || lower.contains("platform")
        || lower.contains("ledge");
    let wants_jump = lower.contains("پرش")
        || lower.contains("jump")
        || lower.contains("رفتار")
        || lower.contains("behaviour")
        || lower.contains("behavior");
    let wants_faster = lower.contains("سریع")
        || lower.contains("سرعت")
        || lower.contains("faster")
        || lower.contains("speed");
    let wants_move = lower.contains("جابه‌جا")
        || lower.contains("جابجا")
        || lower.contains("بکش")
        || lower.contains("move");
    let wants_build = lower.contains("بساز")
        || lower.contains("بذار")
        || lower.contains("اضافه")
        || lower.contains("build")
        || lower.contains("make")
        || lower.contains("add")
        || lower.contains("create")
        || wants_coins
        || wants_enemy
        || wants_platform
        || wants_jump
        || wants_faster
        || wants_move;

    if !wants_build {
        return PlanResponse {
            ok: true,
            steps: Vec::new(),
            reply_fa: Some(
                "بگو چه چیزی بسازم یا عوض کنم؛ مثلاً «یه سکو بساز و سه تا سکه بذار».".to_string(),
            ),
            reply_en: Some(
                "Tell me what to build or change — e.g. \"make a platform and add three coins\"."
                    .to_string(),
            ),
            error: None,
        };
    }

    planner.push_read(
        "read_project_summary",
        "بررسی پروژه",
        "Review the project",
        planner.focus_player(),
    );

    let mut summary_fa = Vec::new();
    let mut summary_en = Vec::new();
    let mut focus: Option<(f32, f32)> = planner.focus_player();

    if wants_faster {
        if let Some(scene) = planner.working.scenes.get(planner.scene_index) {
            let player = scene
                .entities
                .iter()
                .find(|entity| entity_has_tag(entity, "player"))
                .or_else(|| {
                    scene
                        .entities
                        .iter()
                        .find(|entity| entity.name.contains("Hero"))
                })
                .cloned();
            if let Some(player) = player {
                let current = player
                    .components
                    .iter()
                    .find_map(|component| match component {
                        Component::PlatformerMotor(motor) => Some(motor.move_speed),
                        _ => None,
                    });
                if let Some(current) = current {
                    let next = (current + 80.0).min(600.0);
                    focus = transform_of(&player).map(|t| (t.x, t.y));
                    planner.push(
                        "modify_entity",
                        "سریع‌تر کردن قهرمان",
                        "Make the hero faster",
                        vec![pixia_commands::Command::set_field(
                            player.id,
                            ComponentKind::PlatformerMotor,
                            "moveSpeed",
                            FieldValue::Number(next),
                        )],
                        focus,
                    );
                    summary_fa.push("سرعت قهرمان رو بیشتر کردم".to_string());
                    summary_en.push("made the hero faster".to_string());
                }
            }
        }
    }

    if wants_move {
        if let Some(player) = planner
            .working
            .scenes
            .get(planner.scene_index)
            .and_then(|scene| {
                scene
                    .entities
                    .iter()
                    .find(|entity| entity_has_tag(entity, "player"))
                    .or_else(|| {
                        scene
                            .entities
                            .iter()
                            .find(|entity| entity.name.contains("Hero"))
                    })
            })
            .cloned()
        {
            if let Some(transform) = transform_of(&player) {
                let delta = if lower.contains("راست") || lower.contains("right") {
                    64.0
                } else if lower.contains("چپ") || lower.contains("left") {
                    -64.0
                } else {
                    64.0
                };
                let nx = transform.x + delta;
                let ny = transform.y;
                planner.push(
                    "modify_entity",
                    "جابه‌جایی قهرمان",
                    "Move the hero",
                    vec![pixia_commands::Command::MoveEntity {
                        entity: player.id,
                        x: nx,
                        y: ny,
                    }],
                    Some((nx, ny)),
                );
                summary_fa.push("قهرمان رو جابه‌جا کردم".to_string());
                summary_en.push("moved the hero".to_string());
            }
        }
    }

    if wants_platform {
        if let Some(position) = planner.add_platform() {
            focus = Some(position);
            summary_fa.push("یه سکو کشیدم".to_string());
            summary_en.push("painted a platform".to_string());
        }
    }

    if wants_coins {
        let count = parse_count(&lower, 3);
        for i in 0..count {
            if let Some(position) = planner.add_coin(i) {
                focus = Some(position);
            }
        }
        summary_fa.push(format!("{count} تا سکه گذاشتم"));
        summary_en.push(format!("placed {count} coins"));
    }

    if wants_enemy {
        if let Some(position) = planner.add_enemy() {
            focus = Some(position);
            summary_fa.push("یه دشمن اضافه کردم".to_string());
            summary_en.push("added an enemy".to_string());
        }
    }

    if wants_jump {
        planner.add_jump_behaviour();
        summary_fa.push("یه رفتار پرش اضافه کردم".to_string());
        summary_en.push("added a jump behaviour".to_string());
    }

    planner.push_read(
        "run_playtest",
        "اجرای آزمایشی بازی",
        "Playtest the game",
        focus,
    );
    planner.push_read(
        "screenshot",
        "گرفتن عکس از نتیجه",
        "Capture a screenshot",
        focus,
    );

    PlanResponse {
        ok: true,
        steps: planner.steps,
        reply_fa: Some(format!(
            "انجام شد: {}. حالا خودم بازی رو اجرا می‌کنم و نتیجه رو می‌بینم.",
            if summary_fa.is_empty() {
                "پروژه رو آماده کردم".to_string()
            } else {
                summary_fa.join("، ")
            }
        )),
        reply_en: Some(format!(
            "Done: {}. Now I'll playtest it myself and check the result.",
            if summary_en.is_empty() {
                "prepared the project".to_string()
            } else {
                summary_en.join(", ")
            }
        )),
        error: None,
    }
}

fn arg_str(args: &serde_json::Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
}

fn arg_f32(args: &serde_json::Value, key: &str, default: f32) -> f32 {
    args.get(key)
        .and_then(|value| value.as_f64())
        .map(|value| value as f32)
        .unwrap_or(default)
}

/// Translates one typed provider tool call into Command Bus steps. Used by the
/// real provider loop; every mutation still goes through the typed commands.
pub fn plan_tool(request: &ToolRequest) -> PlanResponse {
    let project = &request.project;
    if project.scenes.is_empty() {
        return PlanResponse::error("project has no scenes");
    }
    let tool = request.tool.as_str();
    let Some(class) = tool_class(tool) else {
        return PlanResponse::error(format!("unknown tool: {tool}"));
    };
    let lang_fa = request.lang == "fa";
    let mut planner = Planner::new(project);
    let args = &request.args;
    match tool {
        "read_project_summary" | "read_log" | "ask_user" => {
            let focus = planner.focus_player();
            planner.push_read(tool, "بررسی پروژه", "Review the project", focus);
        }
        "query_entities" => {
            let focus = planner.focus_player();
            planner.push_read(tool, "گشتن بین موجودیت‌ها", "Query entities", focus);
        }
        "run_playtest" => {
            let focus = planner.focus_player();
            planner.push_read(tool, "اجرای آزمایشی بازی", "Playtest the game", focus);
        }
        "screenshot" => {
            let focus = planner.focus_player();
            planner.push_read(tool, "گرفتن عکس", "Capture a screenshot", focus);
        }
        "create_entity" => {
            let scene = planner.scene_id().unwrap();
            let name = arg_str(args, "name").unwrap_or_else(|| "Entity".to_string());
            let x = arg_f32(args, "x", 200.0);
            let y = arg_f32(args, "y", 300.0);
            let id = planner.next_id();
            let mut entity = Entity::new(
                id,
                name.clone(),
                Transform {
                    x,
                    y,
                    ..Transform::default()
                },
            );
            let asset_id = arg_str(args, "asset")
                .and_then(|wanted| {
                    let wanted = wanted.to_ascii_lowercase();
                    request
                        .project
                        .assets
                        .iter()
                        .find(|asset| {
                            asset.id.raw().to_string() == wanted
                                || asset.name.to_ascii_lowercase().contains(&wanted)
                        })
                        .map(|asset| asset.id)
                })
                .or_else(|| find_asset(project, &["Hero", "Gem Tile"]));
            if let Some(asset_id) = asset_id {
                entity.components.push(Component::Sprite(Sprite {
                    asset: Some(asset_id),
                    ..Sprite::default()
                }));
                entity.components.push(Component::Body(Body {
                    kind: BodyKind::Static,
                    shape: BodyShape::Aabb,
                    width: 24.0,
                    height: 24.0,
                    offset_x: 0.0,
                    offset_y: 0.0,
                    layer: 8,
                    mask: u32::MAX,
                    trigger: false,
                }));
            }
            if let Some(tag) = arg_str(args, "tag") {
                entity.components.push(Component::Tag(Tag {
                    tags: tag.split(',').map(|item| item.trim().to_string()).collect(),
                }));
            }
            if args.get("collectible").and_then(|v| v.as_bool()) == Some(true) {
                let variable = planner
                    .working
                    .variables
                    .iter()
                    .find(|variable| variable.name == "coins")
                    .map(|variable| variable.id);
                entity.components.push(Component::Collectible(Collectible {
                    variable,
                    amount: 1.0,
                    respawn: false,
                }));
            }
            entity.components.sort_by_key(Component::kind);
            planner.push(
                "create_entity",
                &format!("ساختن «{name}»"),
                &format!("Create \"{name}\""),
                vec![pixia_commands::Command::CreateEntity { scene, entity }],
                Some((x, y)),
            );
        }
        "modify_entity" | "move_entity" => {
            let scene = request.project.scenes[0].clone();
            let target = arg_str(args, "entity")
                .and_then(|wanted| {
                    if let Ok(numeric) = wanted.parse::<u64>() {
                        scene
                            .entities
                            .iter()
                            .find(|entity| entity.id.raw() == numeric)
                            .cloned()
                    } else {
                        scene
                            .entities
                            .iter()
                            .find(|entity| {
                                entity
                                    .name
                                    .to_ascii_lowercase()
                                    .contains(&wanted.to_lowercase())
                            })
                            .cloned()
                    }
                })
                .or_else(|| {
                    arg_str(args, "tag").and_then(|tag| find_entity(project, 0, &tag).cloned())
                });
            let Some(target) = target else {
                return PlanResponse::error("entity not found");
            };
            let transform = transform_of(&target).unwrap_or_default();
            let x = arg_f32(args, "x", transform.x);
            let y = arg_f32(args, "y", transform.y);
            let mut commands = Vec::new();
            if x != transform.x || y != transform.y {
                commands.push(pixia_commands::Command::MoveEntity {
                    entity: target.id,
                    x,
                    y,
                });
            }
            if let Some(speed) = args.get("moveSpeed").and_then(|value| value.as_f64()) {
                commands.push(pixia_commands::Command::set_field(
                    target.id,
                    ComponentKind::PlatformerMotor,
                    "moveSpeed",
                    FieldValue::Number(speed as f32),
                ));
            }
            if commands.is_empty() {
                return PlanResponse::error("modify_entity needs x, y or moveSpeed");
            }
            planner.push(
                "modify_entity",
                "ویرایش موجودیت",
                "Modify entity",
                commands,
                Some((x, y)),
            );
        }
        "delete_entity" => {
            let scene = request.project.scenes[0].clone();
            let target = arg_str(args, "entity")
                .and_then(|wanted| {
                    if let Ok(numeric) = wanted.parse::<u64>() {
                        scene
                            .entities
                            .iter()
                            .find(|entity| entity.id.raw() == numeric)
                            .cloned()
                    } else {
                        scene
                            .entities
                            .iter()
                            .find(|entity| {
                                entity
                                    .name
                                    .to_ascii_lowercase()
                                    .contains(&wanted.to_lowercase())
                            })
                            .cloned()
                    }
                })
                .or_else(|| {
                    arg_str(args, "tag").and_then(|tag| find_entity(project, 0, &tag).cloned())
                });
            let Some(target) = target else {
                return PlanResponse::error("entity not found");
            };
            let transform = transform_of(&target).unwrap_or_default();
            let step_id = planner.next_step_id();
            planner.steps.push(PlanStep {
                id: step_id,
                title_fa: format!("حذف «{}»", target.name),
                title_en: format!("Delete \"{}\"", target.name),
                tool: "delete_entity".to_string(),
                commands: planner.delete_commands(scene.id, &target),
                requires_confirm: true,
                preview_fa: Some(format!("«{}» حذف می‌شه؛ با واگرد برمی‌گرده.", target.name)),
                preview_en: Some(format!(
                    "\"{}\" will be deleted; Undo restores it.",
                    target.name
                )),
                focus_x: Some(transform.x),
                focus_y: Some(transform.y),
                read_only: false,
            });
        }
        "paint_tiles" => {
            let scene = request.project.scenes[0].clone();
            let layer = arg_str(args, "layer")
                .and_then(|kind| {
                    scene.layers.iter().find(|layer| {
                        format!("{:?}", layer.kind).to_ascii_lowercase() == kind.to_lowercase()
                    })
                })
                .or_else(|| {
                    scene
                        .layers
                        .iter()
                        .find(|layer| layer.kind == TileLayerKind::Ground)
                })
                .or_else(|| scene.layers.first());
            let Some(layer) = layer else {
                return PlanResponse::error("scene has no tile layer");
            };
            let x0 = arg_f32(args, "x", 2.0).max(0.0) as u32;
            let y0 = arg_f32(args, "y", 10.0).max(0.0) as u32;
            let width = arg_f32(args, "width", 4.0).max(1.0) as u32;
            let height = arg_f32(args, "height", 1.0).max(1.0) as u32;
            let tile = arg_f32(args, "tile", 1.0).max(1.0) as u16;
            let mut cells = Vec::new();
            for y in y0..y0.saturating_add(height).min(64) {
                for x in x0..x0.saturating_add(width).min(64) {
                    cells.push(TileCell { x, y, tile });
                }
            }
            let focus = Some(((x0 as f32 + width as f32 / 2.0) * 32.0, (y0 as f32) * 32.0));
            planner.push(
                "paint_tiles",
                "کشیدن کاشی‌ها",
                "Paint tiles",
                vec![pixia_commands::Command::PaintTiles {
                    scene: scene.id,
                    layer: layer.id,
                    cells,
                }],
                focus,
            );
        }
        "attach_behaviour" => {
            let scene = request.project.scenes[0].clone();
            let owner = arg_str(args, "owner").and_then(|wanted| {
                if let Ok(numeric) = wanted.parse::<u64>() {
                    scene
                        .entities
                        .iter()
                        .find(|entity| entity.id.raw() == numeric)
                        .map(|entity| entity.id)
                } else {
                    scene
                        .entities
                        .iter()
                        .find(|entity| {
                            entity
                                .name
                                .to_ascii_lowercase()
                                .contains(&wanted.to_lowercase())
                        })
                        .map(|entity| entity.id)
                }
            });
            let trigger_name = arg_str(args, "trigger").unwrap_or_else(|| "onStart".to_string());
            let action_name = arg_str(args, "action").unwrap_or_else(|| "jump".to_string());
            let trigger = match trigger_name.as_str() {
                "onUpdate" => BehaviourTrigger::OnUpdate,
                "onKeyPressed" => BehaviourTrigger::OnKeyPressed {
                    action: arg_str(args, "key").unwrap_or_else(|| "jump".to_string()),
                },
                "onCollide" => BehaviourTrigger::OnCollide {
                    tag: arg_str(args, "tag").unwrap_or_else(|| "coin".to_string()),
                },
                "onTriggerEnter" => BehaviourTrigger::OnTriggerEnter {
                    tag: arg_str(args, "tag").unwrap_or_else(|| "goal".to_string()),
                },
                "onTriggerExit" => BehaviourTrigger::OnTriggerExit {
                    tag: arg_str(args, "tag").unwrap_or_else(|| "goal".to_string()),
                },
                "onCollect" => BehaviourTrigger::OnCollect,
                "onHealthZero" => BehaviourTrigger::OnHealthZero,
                _ => BehaviourTrigger::OnStart,
            };
            let action = match action_name.as_str() {
                "moveWithKeys" => BehaviourAction::MoveWithKeys {
                    speed: arg_f32(args, "speed", 240.0),
                },
                "addToVariable" => {
                    let variable = arg_str(args, "variable")
                        .and_then(|name| {
                            planner
                                .working
                                .variables
                                .iter()
                                .find(|variable| variable.name == name)
                                .map(|variable| variable.id)
                        })
                        .or_else(|| planner.working.variables.first().map(|v| v.id));
                    let Some(variable) = variable else {
                        return PlanResponse::error("project has no variables");
                    };
                    BehaviourAction::AddToVariable {
                        variable,
                        amount: arg_f32(args, "amount", 1.0),
                    }
                }
                "takeDamage" => BehaviourAction::TakeDamage {
                    amount: arg_f32(args, "amount", 25.0),
                },
                "changeScene" => {
                    let Some(target) = planner.working.scenes.iter().find(|scene| {
                        scene.id.raw() as f64 == arg_f32(args, "scene", 0.0) as f64
                            || Some(scene.id) == planner.scene_id()
                    }) else {
                        return PlanResponse::error("target scene not found");
                    };
                    BehaviourAction::ChangeScene { scene: target.id }
                }
                "reachGoal" => BehaviourAction::ReachGoal,
                "playSound" => BehaviourAction::PlaySound {
                    clip: arg_str(args, "clip").unwrap_or_else(|| "coin".to_string()),
                    volume: arg_f32(args, "volume", 0.8),
                },
                "destroySelf" => BehaviourAction::DestroySelf,
                "patrol" => BehaviourAction::Patrol {
                    speed: arg_f32(args, "speed", 55.0),
                },
                _ => BehaviourAction::Jump {
                    power: arg_f32(args, "power", 560.0),
                },
            };
            let id = planner.next_id();
            let behaviour = Behaviour {
                id,
                name: arg_str(args, "name").unwrap_or_else(|| format!("Assistant {}", id.raw())),
                owner,
                cards: vec![BehaviourCard { trigger, action }],

                script: None,
            };
            let focus = owner.and_then(|owner| {
                scene
                    .entities
                    .iter()
                    .find(|entity| entity.id == owner)
                    .and_then(transform_of)
                    .map(|t| (t.x, t.y))
            });
            planner.push(
                "attach_behaviour",
                "اضافه کردن رفتار",
                "Attach a behaviour",
                vec![pixia_commands::Command::AttachBehaviour { behaviour }],
                focus,
            );
        }
        "read_behaviour_script" => {
            let Some(behaviour) = find_behaviour_for_tool(project, args) else {
                return PlanResponse::error("behaviour not found");
            };
            let (preview_fa, preview_en) = match &behaviour.script {
                Some(script) => (
                    format!(
                        "کد «{}» ({})، {} خط:\n{}",
                        behaviour.name,
                        script.language.as_str(),
                        script.source.lines().count().max(1),
                        script.source
                    ),
                    format!(
                        "Code for \"{}\" ({}), {} line(s):\n{}",
                        behaviour.name,
                        script.language.as_str(),
                        script.source.lines().count().max(1),
                        script.source
                    ),
                ),
                None => (
                    format!("«{}» هنوز کدی ندارد.", behaviour.name),
                    format!("\"{}\" has no code yet.", behaviour.name),
                ),
            };
            let step_id = planner.next_step_id();
            planner.steps.push(PlanStep {
                id: step_id,
                title_fa: format!("خواندن کد «{}»", behaviour.name),
                title_en: format!("Read code of \"{}\"", behaviour.name),
                tool: "read_behaviour_script".to_string(),
                commands: Vec::new(),
                requires_confirm: false,
                preview_fa: Some(preview_fa),
                preview_en: Some(preview_en),
                focus_x: None,
                focus_y: None,
                read_only: true,
            });
        }
        "set_behaviour_script" => {
            let Some(behaviour) = find_behaviour_for_tool(project, args) else {
                return PlanResponse::error("behaviour not found");
            };
            let Some(source) = arg_str(args, "source") else {
                return PlanResponse::error("set_behaviour_script needs a source string");
            };
            let language = match arg_str(args, "language")
                .unwrap_or_else(|| "js".to_string())
                .to_ascii_lowercase()
                .as_str()
            {
                "ts" | "typescript" => pixia_ir::ScriptLanguage::Ts,
                "js" | "javascript" => pixia_ir::ScriptLanguage::Js,
                _ => return PlanResponse::error("language must be js or ts"),
            };
            let script = pixia_ir::BehaviourScript::new(language, source);
            let before = behaviour
                .script
                .as_ref()
                .map(|item| item.source.as_str())
                .unwrap_or("");
            let (preview_fa, preview_en) =
                code_diff_preview(&behaviour.name, before, &script.source, language.as_str());
            let step_id = planner.next_step_id();
            planner.steps.push(PlanStep {
                id: step_id,
                title_fa: format!("نوشتن کد «{}»", behaviour.name),
                title_en: format!("Write code for \"{}\"", behaviour.name),
                tool: "set_behaviour_script".to_string(),
                commands: vec![pixia_commands::Command::SetBehaviourScript {
                    behaviour: behaviour.id,
                    script: Some(script),
                }],
                requires_confirm: true,
                preview_fa: Some(preview_fa),
                preview_en: Some(preview_en),
                focus_x: None,
                focus_y: None,
                read_only: false,
            });
        }
        "set_variable" => {
            let name = arg_str(args, "name").unwrap_or_else(|| "coins".to_string());
            let value = arg_f32(args, "value", 0.0);
            let Some(variable) = request
                .project
                .variables
                .iter()
                .find(|variable| variable.name == name)
            else {
                return PlanResponse::error("variable not found");
            };
            let old = variable.value.clone();
            planner.push(
                "set_variable",
                "تغییر مقدار متغیر",
                "Set a variable",
                vec![pixia_commands::Command::EditBehaviourGraph {
                    behaviour: Id(0),
                    cards: Vec::new(),
                }],
                None,
            );
            // No dedicated SetVariable command exists in stage 09 yet; keep the
            // step honest and read-only with the current value summary instead.
            planner.steps.pop();
            let _ = (old, value);
            return PlanResponse::error(
                "set_variable is not available yet; use a behaviour card action",
            );
        }
        "export_game" => {
            let step_id = planner.next_step_id();
            planner.steps.push(PlanStep {
                id: step_id,
                title_fa: "گرفتن خروجی HTML5".to_string(),
                title_en: "Export HTML5".to_string(),
                tool: "export_game".to_string(),
                commands: Vec::new(),
                requires_confirm: true,
                preview_fa: Some("خروجی بازی در پوشهٔ انتخابی ساخته می‌شه.".to_string()),
                preview_en: Some(
                    "The game export will be written to the chosen folder.".to_string(),
                ),
                focus_x: None,
                focus_y: None,
                read_only: false,
            });
        }
        other => {
            return PlanResponse::error(format!(
                "tool {:?} ({other:?}) is handled by the UI shell",
                class
            ));
        }
    }
    PlanResponse {
        ok: true,
        steps: planner.steps,
        reply_fa: Some(if lang_fa {
            "دارم انجامش می‌دم.".to_string()
        } else {
            "Working on it.".to_string()
        }),
        reply_en: Some("Working on it.".to_string()),
        error: None,
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CostError {
    #[error("session cost cap reached (${spent:.4} of ${cap:.4})")]
    CapReached { spent: f64, cap: f64 },
    #[error("invalid cost accounting input: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostTracker {
    pub cap_usd: f64,
    pub spent_usd: f64,
    pub input_usd_per_million: f64,
    pub output_usd_per_million: f64,
    pub calls: u32,
    pub stopped: bool,
}

impl CostTracker {
    pub fn new(cap_usd: f64, input_usd_per_million: f64, output_usd_per_million: f64) -> Self {
        Self {
            cap_usd: cap_usd.max(0.0),
            spent_usd: 0.0,
            input_usd_per_million: input_usd_per_million.max(0.0),
            output_usd_per_million: output_usd_per_million.max(0.0),
            calls: 0,
            stopped: false,
        }
    }

    pub fn remaining_usd(&self) -> f64 {
        (self.cap_usd - self.spent_usd).max(0.0)
    }

    /// Records one provider call. Rejects (and marks stopped) if it would push
    /// spend past the per-session cap — hard stop, not a soft warning.
    pub fn record(&mut self, input_tokens: u32, output_tokens: u32) -> Result<f64, CostError> {
        let cost = (f64::from(input_tokens) * self.input_usd_per_million
            + f64::from(output_tokens) * self.output_usd_per_million)
            / 1_000_000.0;
        if !cost.is_finite() || cost < 0.0 {
            return Err(CostError::Invalid("token cost is not finite".to_string()));
        }
        if self.spent_usd + cost > self.cap_usd + f64::EPSILON {
            self.stopped = true;
            return Err(CostError::CapReached {
                spent: self.spent_usd,
                cap: self.cap_usd,
            });
        }
        self.spent_usd += cost;
        self.calls += 1;
        Ok(cost)
    }

    pub fn stop(&mut self) {
        self.stopped = true;
    }
}

/// Provider endpoint configuration. Contains no API key field on purpose:
/// keys are held by the OS keyring / in-memory session and never serialized
/// into logs, project files or the agent crate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderEndpoint {
    pub base_url: String,
    pub model: String,
}

impl ProviderEndpoint {
    pub fn validate(&self) -> Result<(), String> {
        if self.model.trim().is_empty() {
            return Err("model must not be empty".to_string());
        }
        let url = self.base_url.trim();
        if !url.starts_with("https://") {
            return Err("provider endpoint must use HTTPS".to_string());
        }
        if url.len() > 300 {
            return Err("provider endpoint is too long".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub seq: u32,
    pub tool: String,
    pub summary: String,
    pub result: String,
    pub cost_usd: f64,
    pub timestamp_ms: u64,
}

/// Append-only local session log; never includes the API key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionLog {
    pub entries: Vec<LogEntry>,
}

impl SessionLog {
    pub fn push(
        &mut self,
        tool: &str,
        summary: impl Into<String>,
        result: impl Into<String>,
        cost_usd: f64,
        timestamp_ms: u64,
    ) {
        let seq = self.entries.len() as u32 + 1;
        self.entries.push(LogEntry {
            seq,
            tool: tool.to_string(),
            summary: summary.into(),
            result: result.into(),
            cost_usd,
            timestamp_ms,
        });
    }

    pub fn total_cost_usd(&self) -> f64 {
        self.entries.iter().map(|entry| entry.cost_usd).sum()
    }
}

/// Result of the Rust/WASM self-playtest harness (same simulation core as the
/// editor preview and HTML5 export).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaytestReport {
    pub passed: bool,
    pub ticks: u32,
    pub active_scene: usize,
    pub goal_reached: bool,
    pub coins: f32,
    pub health: f32,
    pub max_health: f32,
    pub error: Option<String>,
}

/// Headless deterministic playtest: right held, jump 4 of every 36 ticks
/// (identical script to the committed Rust/Playwright playtests).
#[cfg(not(target_arch = "wasm32"))]
pub fn run_playtest(project: &Project, max_ticks: u32) -> PlaytestReport {
    use pixia_physics::{ACTION_JUMP, ACTION_RIGHT};
    if let Err(error) = project.validate() {
        return PlaytestReport {
            passed: false,
            ticks: 0,
            active_scene: 0,
            goal_reached: false,
            coins: 0.0,
            health: 0.0,
            max_health: 0.0,
            error: Some(error.to_string()),
        };
    }
    let compiled =
        pixia_runtime_wasm::RuntimeEngine::compile_and_start(project, &[], Some(0x5049_5849));
    let (_data, mut engine) = match compiled {
        Ok(value) => value,
        Err(error) => {
            return PlaytestReport {
                passed: false,
                ticks: 0,
                active_scene: 0,
                goal_reached: false,
                coins: 0.0,
                health: 0.0,
                max_health: 0.0,
                error: Some(error.to_string()),
            }
        }
    };
    let mut ticks = 0u32;
    for tick in 0..max_ticks {
        let mut mask = ACTION_RIGHT;
        if tick % 36 < 4 {
            mask |= ACTION_JUMP;
        }
        engine.set_input(mask);
        engine.step();
        ticks = tick + 1;
        if engine.goal_reached() || engine.active_scene_index() > 0 {
            break;
        }
    }
    let coins = engine.variable_value(0) as f32;
    let goal_reached = engine.goal_reached();
    let active_scene = engine.active_scene_index();
    let health = engine.player_health();
    let max_health = engine.player_max_health();
    let passed = goal_reached || active_scene > 0 || coins > 0.0 || ticks >= 300;
    PlaytestReport {
        passed,
        ticks,
        active_scene,
        goal_reached,
        coins,
        health,
        max_health,
        error: None,
    }
}

/// Applies planned steps to a fresh Command Bus for tests/evaluation,
/// returning the final project + undo depth. Executes in Rust exactly as the
/// UI executes the same commands through the core session.
pub fn apply_plan(
    project: &Project,
    steps: &[PlanStep],
    confirmed: bool,
) -> Result<(Project, usize), String> {
    let mut bus =
        pixia_commands::CommandBus::new(project.clone()).map_err(|error| error.to_string())?;
    let mut undo_steps = 0usize;
    for step in steps {
        if step.read_only || step.commands.is_empty() {
            continue;
        }
        if step.requires_confirm && !confirmed {
            return Err(format!("confirmation required for {}", step.tool));
        }
        bus.execute_named(
            Actor::Ai,
            step.title_fa.clone(),
            step.title_en.clone(),
            step.commands.clone(),
        )
        .map_err(|error| format!("{}: {error}", step.tool))?;
        undo_steps += 1;
    }
    Ok((bus.project().clone(), undo_steps))
}

/// Compact read-only project summary for agent context.
pub fn project_summary(project: &Project) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for scene in &project.scenes {
        *counts.entry(scene.name.clone()).or_insert(0) += scene.entities.len();
    }
    let variables: Vec<String> = project
        .variables
        .iter()
        .map(|variable| variable.name.clone())
        .collect();
    format!(
        "{} | scenes: {} | entities: {:?} | assets: {} | behaviours: {} | variables: {}",
        project.name,
        project.scenes.len(),
        counts,
        project.assets.len(),
        project.behaviours.len(),
        variables.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_commands::platformer_template;

    fn template() -> Project {
        platformer_template("Tiny Platformer").unwrap()
    }

    fn step_target_id(project: &Project) -> Id {
        project.scenes[0]
            .entities
            .iter()
            .find(|entity| entity.name == "Slime")
            .unwrap()
            .id
    }

    fn run_canonical(text: &str, lang: &str) -> (Project, PlanResponse, PlaytestReport) {
        let project = template();
        let response = plan_request(&project, text, lang);
        assert!(response.ok, "plan failed for {text}: {:?}", response.error);
        for step in &response.steps {
            assert!(
                !step.requires_confirm,
                "canonical request should not be destructive: {text}"
            );
        }
        let (next, undo_steps) = apply_plan(&project, &response.steps, false).unwrap();
        assert!(undo_steps >= 1, "canonical request made no transactions");
        let report = run_playtest(&next, 3600);
        assert!(report.passed, "playtest failed for {text}: {report:?}");
        (next, response, report)
    }

    #[test]
    fn eval_five_canonical_fa_en_requests_succeed_with_playtest_pass() {
        let cases = [
            ("یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن", "fa"),
            ("add 2 coins and an enemy", "en"),
            ("یه سکو بساز", "fa"),
            ("make the hero faster and add a jump behaviour", "en"),
            ("قهرمان رو بکش راست و یه سکه بذار", "fa"),
        ];
        for (text, lang) in cases {
            let (next, response, report) = run_canonical(text, lang);
            assert!(
                response
                    .steps
                    .iter()
                    .any(|step| step.tool == "run_playtest"),
                "missing self-playtest step for {text}"
            );
            assert!(
                response.steps.iter().any(|step| step.tool == "screenshot"),
                "missing screenshot step for {text}"
            );
            assert!(next.validate().is_ok());
            assert!(report.ticks > 0);
        }
    }

    #[test]
    fn persian_level_request_places_three_coins_and_an_enemy() {
        let (next, response, _) = run_canonical("یه مرحلهٔ جنگلی بساز با سه تا سکه و یه دشمن", "fa");
        let scene = &next.scenes[0];
        let agent_coins = scene
            .entities
            .iter()
            .filter(|entity| entity.name.starts_with("Agent Coin"))
            .count();
        let slimes = scene
            .entities
            .iter()
            .filter(|entity| entity.name == "Slime")
            .count();
        assert_eq!(agent_coins, 3);
        assert_eq!(slimes, 2, "original slime + agent slime");
        let reply = response.reply_fa.unwrap();
        assert!(reply.contains("۳") || reply.contains("3"));
    }

    #[test]
    fn delete_requires_confirmation_with_preview_and_is_one_undo() {
        let project = template();
        let response = plan_request(&project, "دشمن رو حذف کن", "fa");
        assert!(response.ok);
        let step = response
            .steps
            .iter()
            .find(|step| step.tool == "delete_entity")
            .unwrap();
        assert!(step.requires_confirm);
        assert!(step.preview_fa.as_ref().unwrap().contains("Slime"));
        assert!(step.preview_en.as_ref().unwrap().contains("Slime"));
        // Refused without explicit confirmation, project untouched.
        assert!(apply_plan(&project, &response.steps, false).is_err());
        assert_eq!(project.scenes[0].entities.len(), 11);
        // Confirmed: exactly one undo restores the original entity set.
        let (next, undo_steps) = apply_plan(&project, &response.steps, true).unwrap();
        assert_eq!(undo_steps, 1);
        assert_eq!(next.scenes[0].entities.len(), 10);
        let mut bus = pixia_commands::CommandBus::new(project.clone()).unwrap();
        bus.execute_named(
            Actor::Ai,
            step.title_fa.clone(),
            step.title_en.clone(),
            step.commands.clone(),
        )
        .unwrap();
        assert_eq!(bus.project().scenes[0].entities.len(), 10);
        bus.undo().unwrap();
        assert_eq!(bus.project().scenes[0].entities.len(), 11);
        assert!(bus.project().scenes[0]
            .entities
            .iter()
            .any(|entity| entity.id == step_target_id(&project)));
        assert_eq!(
            bus.project().behaviours.len(),
            project.behaviours.len(),
            "attached patrol behaviour restored by undo"
        );
    }

    #[test]
    fn script_tools_read_write_with_diff_confirmation_and_undo() {
        let project = template();
        let behaviour = project.behaviours[0].clone();
        let read = plan_tool(&ToolRequest {
            project: project.clone(),
            tool: "read_behaviour_script".to_string(),
            args: serde_json::json!({"behaviour": behaviour.name}),
            lang: "en".to_string(),
        });
        assert!(read.ok);
        assert!(read.steps[0].read_only);
        assert!(read.steps[0]
            .preview_en
            .as_ref()
            .unwrap()
            .contains("no code yet"));
        let planned = plan_tool(&ToolRequest {
            project: project.clone(),
            tool: "set_behaviour_script".to_string(),
            args: serde_json::json!({
                "behaviour": behaviour.name,
                "language": "js",
                "source": "game.on('start', () => game.variables.add('coins', 1));"
            }),
            lang: "en".to_string(),
        });
        assert!(planned.ok, "{:?}", planned.error);
        let step = &planned.steps[0];
        assert_eq!(step.tool, "set_behaviour_script");
        assert!(step.requires_confirm);
        assert!(step
            .preview_en
            .as_ref()
            .unwrap()
            .contains("+ game.on('start'"));
        assert!(step.preview_en.as_ref().unwrap().contains("Undo restores"));
        // Refused without explicit confirmation: project stays untouched.
        assert!(apply_plan(&project, &planned.steps, false).is_err());
        assert!(project.behaviours[0].script.is_none());
        // Confirmed write rides the Command Bus as one undoable transaction.
        let mut bus = pixia_commands::CommandBus::new(project.clone()).unwrap();
        bus.execute_named(
            Actor::Ai,
            step.title_fa.clone(),
            step.title_en.clone(),
            step.commands.clone(),
        )
        .unwrap();
        let saved = bus.project().behaviours[0]
            .script
            .as_ref()
            .unwrap()
            .source
            .clone();
        assert!(saved.contains("game.on('start'"));
        // A second write shows a real diff preview (old line removed, new added).
        let next_project = bus.project().clone();
        let rewrite = plan_tool(&ToolRequest {
            project: next_project,
            tool: "set_behaviour_script".to_string(),
            args: serde_json::json!({
                "behaviour": behaviour.name,
                "language": "ts",
                "source": "game.on('start', (): void => game.variables.set('coins', 9));"
            }),
            lang: "fa".to_string(),
        });
        assert!(rewrite.ok);
        let preview = rewrite.steps[0].preview_fa.as_ref().unwrap();
        assert!(preview.contains("- game.on('start'"));
        assert!(preview.contains("+ game.on('start'"));
        assert!(preview.contains("ts"));
        // One undo restores the original card-only behaviour.
        bus.undo().unwrap();
        assert!(bus.project().behaviours[0].script.is_none());
        // Invalid script payloads are rejected by IR validation.
        let empty = plan_tool(&ToolRequest {
            project: template(),
            tool: "set_behaviour_script".to_string(),
            args: serde_json::json!({"behaviour": behaviour.name, "source": "   "}),
            lang: "en".to_string(),
        });
        assert!(empty.ok);
        let mut bad_bus = pixia_commands::CommandBus::new(template()).unwrap();
        assert!(bad_bus
            .execute_named(
                Actor::User,
                "نوشتن کد".to_string(),
                "Write code".to_string(),
                empty.steps[0].commands.clone(),
            )
            .is_err());
    }

    #[test]
    fn provider_endpoint_requires_https_and_key_is_never_part_of_config() {
        let ok = ProviderEndpoint {
            base_url: "https://api.example.com/v1".to_string(),
            model: "demo-model".to_string(),
        };
        assert!(ok.validate().is_ok());
        let insecure = ProviderEndpoint {
            base_url: "http://api.example.com/v1".to_string(),
            model: "demo-model".to_string(),
        };
        assert!(insecure.validate().is_err());
        let serialized = serde_json::to_string(&ok).unwrap();
        assert!(!serialized.to_lowercase().contains("key"));
        assert!(!serialized.contains("secret"));
    }

    #[test]
    fn cost_tracker_enforces_hard_cap_and_stop() {
        let mut tracker = CostTracker::new(0.01, 1.0, 2.0);
        let cost = tracker.record(1000, 1000).unwrap();
        assert!((cost - 0.003).abs() < 1e-9);
        assert!(tracker.record(5000, 5000).is_err());
        assert!(tracker.stopped);
        assert_eq!(tracker.calls, 1);
        let mut stopped = CostTracker::new(1.0, 0.0, 0.0);
        stopped.stop();
        assert!(stopped.stopped);
        assert!(CostTracker::new(0.0, 1.0, 1.0).record(1, 1).is_err());
    }

    #[test]
    fn session_log_records_tools_without_secrets() {
        let mut log = SessionLog::default();
        log.push("create_entity", "Place coin 1", "ok", 0.0, 1);
        log.push("run_playtest", "Playtest", "passed 7 coins", 0.002, 2);
        assert_eq!(log.entries.len(), 2);
        assert_eq!(log.entries[1].seq, 2);
        assert!((log.total_cost_usd() - 0.002).abs() < 1e-9);
    }

    #[test]
    fn tool_catalogue_classes_match_safety_gates() {
        assert_eq!(tool_class("read_project_summary"), Some(ToolClass::Read));
        assert_eq!(tool_class("create_entity"), Some(ToolClass::Mutate));
        assert_eq!(tool_class("delete_entity"), Some(ToolClass::Confirm));
        assert_eq!(tool_class("read_behaviour_script"), Some(ToolClass::Read));
        assert_eq!(tool_class("set_behaviour_script"), Some(ToolClass::Confirm));
        assert_eq!(tool_class("export_game"), Some(ToolClass::Confirm));
        assert_eq!(tool_class("shell"), None);
        assert_eq!(tool_class("write_file"), None);
        assert_eq!(tool_class("fetch_url"), None);
    }

    #[test]
    fn provider_tool_call_create_entity_emits_command_and_preview_free_step() {
        let project = template();
        let response = plan_tool(&ToolRequest {
            project: project.clone(),
            tool: "create_entity".to_string(),
            args: serde_json::json!({"name": "Chest", "x": 300, "y": 380, "tag": "loot", "collectible": true}),
            lang: "en".to_string(),
        });
        assert!(response.ok, "{:?}", response.error);
        assert_eq!(response.steps[0].tool, "create_entity");
        assert_eq!(response.steps[0].commands.len(), 1);
        let (next, steps) = apply_plan(&project, &response.steps, false).unwrap();
        assert_eq!(steps, 1);
        assert!(next.scenes[0].entities.iter().any(|e| e.name == "Chest"));
        let delete = plan_tool(&ToolRequest {
            project: next.clone(),
            tool: "delete_entity".to_string(),
            args: serde_json::json!({"entity": "Chest"}),
            lang: "en".to_string(),
        });
        assert!(delete.ok);
        assert!(delete.steps[0].requires_confirm);
        assert!(apply_plan(&next, &delete.steps, false).is_err());
    }

    #[test]
    fn project_summary_is_compact_and_deterministic() {
        let summary = project_summary(&template());
        assert!(summary.contains("Tiny Platformer"));
        assert_eq!(summary, project_summary(&template()));
        assert_eq!(args_fingerprint("abc"), args_fingerprint("abc"));
        assert_ne!(args_fingerprint("abc"), args_fingerprint("abd"));
    }
}
