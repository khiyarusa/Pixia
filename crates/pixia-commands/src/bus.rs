#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

use pixia_ir::{Project, ValidationError};

use crate::command::{Actor, Command, CommandError, IrCommand};
use crate::history::{History, HistoryError, LogEntry, Transaction};

/// The one Command Bus. Every edit rides through here; views never mutate IR.
///
/// Contract (docs/01, docs/09):
/// - Transactions are all-or-nothing; one transaction is one Undo step.
/// - Validation runs before commit; failed commands change nothing.
/// - Undo/redo restore byte-identical IR.
/// - History is bounded (default 200) and persisted as `history.json`.
pub struct CommandBus {
    project: Project,
    history: History,
}

impl CommandBus {
    /// Opens a bus around a validated project.
    pub fn new(project: Project) -> Result<Self, ValidationError> {
        project.validate()?;
        Ok(Self {
            project,
            history: History::default(),
        })
    }

    pub fn with_history(project: Project, history: History) -> Result<Self, ValidationError> {
        project.validate()?;
        Ok(Self { project, history })
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn log(&self) -> &[LogEntry] {
        self.history.log()
    }

    pub fn history_json(&self) -> Result<String, HistoryError> {
        self.history.to_json()
    }

    /// Restores the persisted bounded history (last-session undo).
    pub fn restore_history_json(&mut self, json: &str) -> Result<(), HistoryError> {
        self.history = History::from_json(json)?;
        Ok(())
    }

    /// Executes commands as one transaction with automatically derived labels.
    pub fn execute(
        &mut self,
        actor: Actor,
        commands: Vec<Command>,
    ) -> Result<Transaction, CommandError> {
        if commands.len() == 1 {
            let command = &commands[0];
            let label_fa = command.label_fa();
            let label_en = command.label_en();
            self.execute_named(actor, label_fa, label_en, commands)
        } else {
            let count = commands.len();
            self.execute_named(
                actor,
                format!("{count} تغییر"),
                format!("{count} edits"),
                commands,
            )
        }
    }

    /// Executes commands as one labelled transaction (used by UI gestures and AI plans).
    ///
    /// Requires: `commands` is non-empty and every command's preconditions hold.
    /// Ensures: on `Ok`, project changed atomically, transaction is undoable and
    /// logged; on `Err`, project and history are unchanged.
    pub fn execute_named(
        &mut self,
        actor: Actor,
        label_fa: impl Into<String>,
        label_en: impl Into<String>,
        commands: Vec<Command>,
    ) -> Result<Transaction, CommandError> {
        if commands.is_empty() {
            return Err(CommandError::EmptyTransaction);
        }
        let label_fa = label_fa.into();
        let label_en = label_en.into();

        let mut working = self.project.clone();
        let mut inverses = Vec::with_capacity(commands.len());
        let mut events = Vec::new();

        for command in &commands {
            let before = working.clone();
            command.apply(&mut working)?;
            let inverse = command.inverse(&before, &working)?;
            events.extend(command.changes(&before, &working));
            inverses.push(inverse);
        }
        working.validate()?;

        let timestamp_ms = now_ms();
        let transaction = Transaction {
            label_fa: label_fa.clone(),
            label_en: label_en.clone(),
            actor,
            timestamp_ms,
            commands: commands.clone(),
            inverses,
            events: events.clone(),
        };

        self.project = working;
        self.history.push(transaction.clone());
        self.history.log_entry(LogEntry {
            actor,
            label_fa,
            label_en,
            timestamp_ms,
            commands,
            events,
        });
        Ok(transaction)
    }

    /// Undoes the latest transaction. Returns `Ok(None)` when nothing to undo.
    pub fn undo(&mut self) -> Result<Option<Transaction>, CommandError> {
        let Some(transaction) = self.history.pop_undo() else {
            return Ok(None);
        };
        let mut working = self.project.clone();
        let result = (|| -> Result<(), CommandError> {
            for inverse in transaction.inverses.iter().rev() {
                inverse.apply(&mut working)?;
            }
            working.validate()?;
            Ok(())
        })();
        if let Err(error) = result {
            self.history.push_undo(transaction);
            return Err(error);
        }
        self.project = working;
        let timestamp_ms = now_ms();
        let label_fa = format!("واگرد: {}", transaction.label_fa);
        let label_en = format!("Undo: {}", transaction.label_en);
        self.history.push_redo(transaction.clone());
        self.history.log_entry(LogEntry {
            actor: transaction.actor,
            label_fa,
            label_en,
            timestamp_ms,
            commands: transaction.inverses.iter().rev().cloned().collect(),
            events: Vec::new(),
        });
        Ok(Some(transaction))
    }

    /// Redoes the latest undone transaction. Returns `Ok(None)` when nothing to redo.
    pub fn redo(&mut self) -> Result<Option<Transaction>, CommandError> {
        let Some(transaction) = self.history.pop_redo() else {
            return Ok(None);
        };
        let mut working = self.project.clone();
        let result = (|| -> Result<(), CommandError> {
            for command in &transaction.commands {
                command.apply(&mut working)?;
            }
            working.validate()?;
            Ok(())
        })();
        if let Err(error) = result {
            self.history.push_redo(transaction);
            return Err(error);
        }
        self.project = working;
        let timestamp_ms = now_ms();
        let label_fa = format!("دوباره: {}", transaction.label_fa);
        let label_en = format!("Redo: {}", transaction.label_en);
        self.history.push_undo(transaction.clone());
        self.history.log_entry(LogEntry {
            actor: transaction.actor,
            label_fa,
            label_en,
            timestamp_ms,
            commands: transaction.commands.clone(),
            events: transaction.events.clone(),
        });
        Ok(Some(transaction))
    }

    /// Executes a single command (convenience for forms/buttons).
    pub fn execute_one(
        &mut self,
        actor: Actor,
        command: Command,
    ) -> Result<Transaction, CommandError> {
        self.execute(actor, vec![command])
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Browser-preview WASM has no system clock: use a monotonic counter so every
/// transaction still gets a unique, ordered timestamp in the audit log.
#[cfg(target_arch = "wasm32")]
fn now_ms() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pixia_ir::{
        deserialize_project, serialize_project, Asset, AssetKind, Component, Entity, Id, Project,
        Scene, Transform, Variable, VariableValue,
    };

    fn demo() -> (Project, Id, Id, Id) {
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
        hero.components.push(Component::Sprite(Default::default()));
        scene.entities.push(hero);
        project.scenes.push(scene);
        (project, scene_id, entity_id, asset_id)
    }

    #[test]
    fn transaction_undo_redo_round_trip_exact_bytes() {
        let (project, scene_id, entity_id, _) = demo();
        let initial = serialize_project(&project).unwrap();
        let mut bus = CommandBus::new(project).unwrap();

        bus.execute(
            Actor::User,
            vec![
                Command::move_entity(entity_id, 30.0, 40.0),
                Command::set_field(
                    entity_id,
                    pixia_ir::ComponentKind::Sprite,
                    "opacity",
                    pixia_ir::FieldValue::Number(0.5),
                ),
                Command::CreateEntity {
                    scene: scene_id,
                    entity: Entity::new(
                        Id(5),
                        "Coin",
                        Transform {
                            x: 1.0,
                            y: 2.0,
                            ..Transform::default()
                        },
                    ),
                },
            ],
        )
        .unwrap();
        let after_edit = serialize_project(bus.project()).unwrap();
        assert_eq!(bus.log().len(), 1);
        assert_eq!(bus.history().undo_depth(), 1);

        assert!(bus.undo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), initial);
        assert_eq!(bus.history().redo_depth(), 1);

        assert!(bus.redo().unwrap().is_some());
        assert_eq!(serialize_project(bus.project()).unwrap(), after_edit);
    }

    #[test]
    fn history_is_bounded_to_limit() {
        let (project, _, entity_id, _) = demo();
        let mut bus = CommandBus::new(project).unwrap();
        for step in 0..205 {
            bus.execute_one(
                Actor::User,
                Command::move_entity(entity_id, step as f32, 0.0),
            )
            .unwrap();
        }
        assert_eq!(bus.history().undo_depth(), 200);
        while bus.undo().unwrap().is_some() {}
        assert_eq!(bus.history().undo_depth(), 0);
        assert_eq!(bus.history().redo_depth(), 200);
    }

    #[test]
    fn history_json_round_trip_survives_restart() {
        let (project, _, entity_id, _) = demo();
        let initial = serialize_project(&project).unwrap();
        let mut bus = CommandBus::new(project).unwrap();
        bus.execute_one(Actor::Ai, Command::move_entity(entity_id, 99.0, 12.0))
            .unwrap();
        let project_json = serialize_project(bus.project()).unwrap();
        let history_json = bus.history_json().unwrap();

        let reopened = deserialize_project(&project_json).unwrap();
        let mut restarted = CommandBus::new(reopened).unwrap();
        restarted.restore_history_json(&history_json).unwrap();
        assert!(restarted.undo().unwrap().is_some());
        assert_eq!(serialize_project(restarted.project()).unwrap(), initial);
    }

    #[test]
    fn events_identify_changed_ids() {
        let (project, _, entity_id, _) = demo();
        let mut bus = CommandBus::new(project).unwrap();
        let tx = bus
            .execute_one(Actor::User, Command::move_entity(entity_id, 5.0, 6.0))
            .unwrap();
        assert_eq!(tx.events.len(), 1);
        assert_eq!(tx.events[0].entity_id, Some(entity_id));
        assert_eq!(tx.events[0].kind, crate::ChangeKind::EntityMoved);
    }
}
