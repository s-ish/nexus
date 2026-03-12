use serde::{Deserialize, Serialize};

/// A log entry in the Raft log
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    /// Term when entry was received by leader
    pub term: u64,
    /// Command to be executed by state machine
    pub command: LogCommand,
    /// Index in log (1-based)
    pub index: u64,
}

impl LogEntry {
    pub fn new(term: u64, command: LogCommand, index: u64) -> Self {
        Self { term, command, index }
    }
}

/// Commands that can be replicated via Raft
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogCommand {
    /// No-op command for testing
    NoOp,
    /// Set a key-value pair in the replicated state machine
    Set { key: String, value: String },
    /// Delete a key
    Delete { key: String },
    /// Custom command (for extensibility)
    Custom { payload: Vec<u8> },
}

impl LogCommand {
    pub fn as_bytes(&self) -> Vec<u8> {
        match self {
            LogCommand::NoOp => Vec::new(),
            LogCommand::Set { key, value } => {
                format!("SET {}:{}", key, value).into_bytes()
            }
            LogCommand::Delete { key } => {
                format!("DEL {}", key).into_bytes()
            }
            LogCommand::Custom { payload } => payload.clone(),
        }
    }
}

/// Replicated state machine (simplified key-value store)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplicatedState {
    /// The actual state (key-value store)
    data: std::collections::HashMap<String, String>,
    /// Last applied log index
    last_applied: u64,
}

impl ReplicatedState {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
            last_applied: 0,
        }
    }

    /// Apply a log command to the state machine
    pub fn apply(&mut self, entry: &LogEntry) {
        match &entry.command {
            LogCommand::NoOp => {}
            LogCommand::Set { key, value } => {
                self.data.insert(key.clone(), value.clone());
            }
            LogCommand::Delete { key } => {
                self.data.remove(key);
            }
            LogCommand::Custom { payload } => {
                // In a real implementation, would have plugin system
                eprintln!("Custom command received: {} bytes", payload.len());
            }
        }
        self.last_applied = entry.index;
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl Default for ReplicatedState {
    fn default() -> Self {
        Self::new()
    }
}
