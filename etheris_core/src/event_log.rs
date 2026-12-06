use std::collections::VecDeque;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MAX_EVENT_LOG_ENTRIES: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventLogKind {
    System,
    Lineage,
    Death,
    Relic,
    Idle,
    Combat,
    Quest,
}

impl std::fmt::Display for EventLogKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::System => "system",
            Self::Lineage => "lineage",
            Self::Death => "death",
            Self::Relic => "relic",
            Self::Idle => "idle",
            Self::Combat => "combat",
            Self::Quest => "quest",
        };
        f.write_str(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventLogEntry {
    pub timestamp: DateTime<Utc>,
    pub kind: EventLogKind,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EventLog {
    entries: VecDeque<EventLogEntry>,
}

impl EventLog {
    pub fn push(&mut self, kind: EventLogKind, message: impl Into<String>) {
        if self.entries.len() >= MAX_EVENT_LOG_ENTRIES {
            self.entries.pop_front();
        }
        self.entries.push_back(EventLogEntry {
            timestamp: Utc::now(),
            kind,
            message: message.into(),
        });
    }

    pub fn entries(&self) -> &VecDeque<EventLogEntry> {
        &self.entries
    }

    pub fn latest(&self, limit: usize) -> Vec<&EventLogEntry> {
        self.entries.iter().rev().take(limit).collect()
    }
}
