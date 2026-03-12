//! Raft consensus algorithm implementation
//!
//! Full implementation of the Raft consensus algorithm with:
//! - Leader election
//! - Log replication
//! - Fault tolerance
//! - Persistent and volatile state
//! - Cluster membership changes (basic)

pub mod node;
pub mod rpc;
pub mod state;
pub mod log;
pub mod persistence;

pub use node::RaftNode;
pub use rpc::{Message, AppendEntriesArgs, AppendEntriesResult, RequestVoteArgs, RequestVoteResult};
pub use state::{RaftState, NodeState, Role};
pub use log::LogEntry;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raft_leader_election() {
        // Will implement
    }
}
