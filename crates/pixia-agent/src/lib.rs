//! In-tool AI agent surface over the Command Bus.
//!
//! Contract (docs/07, docs/11):
//! - The AI acts only through typed commands, never a privileged IR backdoor.
//! - API key lives in the OS keyring, never in the repo or project files.
//! - Destructive/broad/export actions need explicit confirmation; every
//!   transaction is reversible in one Undo step and fully logged.
//!
//! Stage 00 defines the actor identity used by the command log.

/// Who executed a command. Serialized into the audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    User,
    Ai,
    System,
}

impl Actor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Ai => "ai",
            Self::System => "system",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actors_have_stable_log_names() {
        assert_eq!(Actor::User.as_str(), "user");
        assert_eq!(Actor::Ai.as_str(), "ai");
        assert_eq!(Actor::System.as_str(), "system");
    }
}
