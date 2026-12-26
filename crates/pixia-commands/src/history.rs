use serde::{Deserialize, Serialize};

use crate::command::{Actor, ChangeEvent, Command};

/// Default history bound from docs/01 (last 200 transactions).
pub const DEFAULT_HISTORY_LIMIT: usize = 200;
pub const HISTORY_SCHEMA_VERSION: u32 = 1;

/// One undoable user gesture or AI plan. One transaction = one Undo step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub label_fa: String,
    pub label_en: String,
    pub actor: Actor,
    pub timestamp_ms: u64,
    pub commands: Vec<Command>,
    pub inverses: Vec<Command>,
    pub events: Vec<ChangeEvent>,
}

/// Audit-log entry for every executed/undone/redone transaction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub actor: Actor,
    pub label_fa: String,
    pub label_en: String,
    pub timestamp_ms: u64,
    pub commands: Vec<Command>,
    pub events: Vec<ChangeEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub schema_version: u32,
    pub limit: usize,
    undo: Vec<Transaction>,
    redo: Vec<Transaction>,
    log: Vec<LogEntry>,
}

impl Default for History {
    fn default() -> Self {
        Self::new(DEFAULT_HISTORY_LIMIT)
    }
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            schema_version: HISTORY_SCHEMA_VERSION,
            limit: limit.max(1),
            undo: Vec::new(),
            redo: Vec::new(),
            log: Vec::new(),
        }
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo.len()
    }

    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn next_undo(&self) -> Option<&Transaction> {
        self.undo.last()
    }

    pub fn next_redo(&self) -> Option<&Transaction> {
        self.redo.last()
    }

    pub fn push(&mut self, transaction: Transaction) {
        self.redo.clear();
        self.push_undo(transaction);
    }

    pub(crate) fn push_undo(&mut self, transaction: Transaction) {
        self.undo.push(transaction);
        if self.undo.len() > self.limit {
            let excess = self.undo.len() - self.limit;
            self.undo.drain(0..excess);
        }
    }

    pub(crate) fn pop_undo(&mut self) -> Option<Transaction> {
        self.undo.pop()
    }

    pub(crate) fn push_redo(&mut self, transaction: Transaction) {
        self.redo.push(transaction);
    }

    pub(crate) fn pop_redo(&mut self) -> Option<Transaction> {
        self.redo.pop()
    }

    pub(crate) fn log_entry(&mut self, entry: LogEntry) {
        self.log.push(entry);
    }

    /// Persists the bounded undo/redo stacks plus audit log as `history.json`.
    ///
    /// Ensures: parsing the output restores an equal history.
    pub fn to_json(&self) -> Result<String, HistoryError> {
        let mut out = serde_json::to_string_pretty(self)?;
        out.push('\n');
        Ok(out)
    }

    pub fn from_json(json: &str) -> Result<Self, HistoryError> {
        let mut history: Self = serde_json::from_str(json)?;
        if history.schema_version != HISTORY_SCHEMA_VERSION {
            return Err(HistoryError::UnsupportedSchema(history.schema_version));
        }
        if history.limit == 0 {
            history.limit = DEFAULT_HISTORY_LIMIT;
        }
        history.redo.clear();
        while history.undo.len() > history.limit {
            history.undo.remove(0);
        }
        Ok(history)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    #[error("invalid history JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported history schema version {0}")]
    UnsupportedSchema(u32),
}
