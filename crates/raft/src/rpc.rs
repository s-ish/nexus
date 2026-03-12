use serde::{Deserialize, Serialize};
use crate::log::LogEntry;
use crate::state::RaftState;

/// Internal messages between Raft nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    /// AppendEntries RPC (also used as heartbeat)
    AppendEntries(AppendEntriesArgs),
    /// AppendEntries response
    AppendEntriesResult(AppendEntriesResult),

    /// RequestVote RPC
    RequestVote(RequestVoteArgs),
    /// RequestVote response
    RequestVoteResult(RequestVoteResult),

    /// Client command (only sent to leader)
    ClientCommand {
        command: LogCommand,
        client_id: u64,
        sequence: u64,
    },
}

/// Arguments for AppendEntries RPC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendEntriesArgs {
    /// Leader's term
    pub term: u64,
    /// Leader ID for followers to redirect clients
    pub leader_id: u64,
    /// Previous log entry index (for consistency check)
    pub prev_log_index: u64,
    /// Term of previous log entry
    pub prev_log_term: u64,
    /// Log entries to store (empty for heartbeat)
    pub entries: Vec<LogEntry>,
    /// Leader's commit index
    pub leader_commit: u64,
}

/// Results of AppendEntries RPC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendEntriesResult {
    /// Current term, for leader to update itself
    pub term: u64,
    /// True if follower succeeded
    pub success: bool,
    /// Index of last stored entry (for optimization)
    pub last_index: u64,
}

impl AppendEntriesResult {
    pub fn success(term: u64, last_index: u64) -> Self {
        Self {
            term,
            success: true,
            last_index,
        }
    }

    pub fn failure(term: u64) -> Self {
        Self {
            term,
            success: false,
            last_index: 0,
        }
    }
}

/// Arguments for RequestVote RPC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestVoteArgs {
    /// Candidate's term
    pub term: u64,
    /// Candidate ID
    pub candidate_id: u64,
    /// Index of candidate's last log entry
    pub last_log_index: u64,
    /// Term of candidate's last log entry
    pub last_log_term: u64,
}

/// Results of RequestVote RPC
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestVoteResult {
    /// Current term, for candidate to update itself
    pub term: u64,
    /// True if candidate received vote
    pub vote_granted: bool,
}

impl RequestVoteResult {
    pub fn granted(term: u64) -> Self {
        Self {
            term,
            vote_granted: true,
        }
    }

    pub fn denied(term: u64) -> Self {
        Self {
            term,
            vote_granted: false,
        }
    }
}

/// Convenience re-export for log commands
pub use crate::log::LogCommand;
