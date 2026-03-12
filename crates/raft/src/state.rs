use serde::{Deserialize, Serialize};
use crate::rpc::Message;

/// Persistent state on all servers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentState {
    /// Latest term server has seen (initialized to 0 on first boot, increases monotonically)
    pub current_term: u64,
    /// CandidateId that received vote in current term (or null if none)
    pub voted_for: Option<u64>,
    /// Log entries; each entry contains command for state machine, and term when entry was received
    pub log: Vec<LogEntry>,
}

/// Volatile state on all servers
#[derive(Debug, Clone)]
pub struct VolatileState {
    /// Index of highest log entry known to be committed (initialized to 0, increases monotonically)
    pub commit_index: u64,
    /// Index of highest log entry applied to state machine (initialized to 0, increases monotonically)
    pub last_applied: u64,
}

/// Raft node role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Follower,
    Candidate,
    Leader,
}

/// Node state combines persistent, volatile, and runtime state
#[derive(Debug, Clone)]
pub struct RaftState {
    /// Persistent state
    pub persistent: PersistentState,
    /// Volatile state
    pub volatile: VolatileState,
    /// Current role
    pub role: Role,
    /// Node ID
    pub node_id: u64,
    /// Leader ID (if known, for routing)
    pub leader_id: Option<u64>,
    /// Election timer (in simulation ticks)
    pub election_timeout: u64,
    /// Time remaining until election timeout
    pub election_remaining: u64,
    /// Heartbeat interval (for leaders)
    pub heartbeat_interval: u64,
    /// Time since last heartbeat/RPC
    pub time_since_last_rpc: u64,
    /// Known cluster members
    pub cluster_members: Vec<u64>,
}

impl RaftState {
    pub fn new(node_id: u64, cluster_members: Vec<u64>) -> Self {
        let persistent = PersistentState {
            current_term: 0,
            voted_for: None,
            log: Vec::new(),
        };

        let volatile = VolatileState {
            commit_index: 0,
            last_applied: 0,
        };

        Self {
            persistent,
            volatile,
            role: Role::Follower,
            node_id,
            leader_id: None,
            election_timeout: 150 + fastrand::u64(0..=150), // Randomized 150-300ms
            election_remaining: 0, // Will be set on first tick
            heartbeat_interval: 50, // 50ms heartbeat
            time_since_last_rpc: 0,
            cluster_members,
        }
    }

    /// Check if this node is the leader
    pub fn is_leader(&self) -> bool {
        self.role == Role::Leader
    }

    /// Check if a log entry is from the current term
    pub fn is_log_up_to_date(&self, last_log_index: u64, last_log_term: u64) -> bool {
        let my_last_index = self.persistent.log.len() as u64;
        let my_last_term = self.persistent.log.last().map(|e| e.term).unwrap_or(0);

        if last_log_term != my_last_term {
            last_log_term > my_last_term
        } else {
            last_log_index >= my_last_index
        }
    }
}

impl Default for PersistentState {
    fn default() -> Self {
        Self {
            current_term: 0,
            voted_for: None,
            log: Vec::new(),
        }
    }
}

impl Default for VolatileState {
    fn default() -> Self {
        Self {
            commit_index: 0,
            last_applied: 0,
        }
    }
}
