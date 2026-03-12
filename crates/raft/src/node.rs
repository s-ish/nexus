use super::{
    log::{LogCommand, LogEntry, ReplicatedState},
    persistence::PersistentStore,
    rpc::{AppendEntriesArgs, AppendEntriesResult, Message, RequestVoteArgs, RequestVoteResult},
    state::{RaftState, Role},
};
use nexus_core::{component::Component, entity::EntityId, event::EventQueue, system::System, time::SimulationTime};
use std::any::TypeId;

/// Main Raft node component
pub struct RaftNode {
    /// Unique node identifier
    pub node_id: u64,
    /// Cluster members
    pub cluster_members: Vec<u64>,
    /// Raft state (combines persistent, volatile, and runtime)
    pub state: RaftState,
    /// Replicated state machine
    pub state_machine: ReplicatedState,
    /// Persistent storage
    pub storage: Box<dyn PersistentStore>,
    /// Pending responses awaiting from followers
    pub pending_append_entries: std::collections::HashMap<u64, AppendEntriesArgs>,
    /// Number of successful AppendEntries responses needed for commit
    pub quorum_size: usize,
}

impl RaftNode {
    pub fn new(
        node_id: u64,
        cluster_members: Vec<u64>,
        storage: Box<dyn PersistentStore>,
    ) -> Self {
        let state = RaftState::new(node_id, cluster_members.clone());
        let quorum_size = cluster_members.len() / 2 + 1;

        Self {
            node_id,
            cluster_members: cluster_members.clone(),
            state,
            state_machine: ReplicatedState::new(),
            storage,
            pending_append_entries: std::collections::HashMap::new(),
            quorum_size,
        }
    }

    /// Initialize persistent state from storage
    pub fn load_from_storage(&mut self) {
        if let Some(saved_state) = self.storage.load_state() {
            self.state.persistent = saved_state;
            self.state.volatile = RaftState::new(
                self.node_id,
                self.cluster_members.clone(),
            )
            .volatile;
        }

        // Load log entries
        let log = self.storage.load_log();
        self.state.persistent.log = log;
        self.state_machine = ReplicatedState::new(); // In production, would snapshot

        // Set election timer
        self.state.election_remaining = self.state.election_timeout;
    }

    /// Convert to follower role
    fn become_follower(&mut self, term: u64) {
        self.state.role = Role::Follower;
        self.state.persistent.current_term = term;
        self.state.leader_id = None;
        self.state.election_remaining = self.state.election_timeout;
    }

    /// Convert to candidate role and start election
    fn become_candidate(&mut self) {
        self.state.role = Role::Candidate;
        self.state.persistent.current_term += 1;
        self.state.voted_for = Some(self.node_id);
        self.save_persistent_state();

        // Reset election timer
        self.state.election_remaining = self.state.election_timeout;
    }

    /// Convert to leader role
    fn become_leader(&mut self) {
        self.state.role = Role::Leader;
        self.state.leader_id = Some(self.node_id);

        // Initialize leader's volatile state for uncommitted entries
        let last_log_index = self.state.persistent.log.len() as u64;
        // In full implementation, would re-initialize nextIndex and matchIndex per follower

        // Send initial empty AppendEntries (heartbeat) to establish authority
    }

    /// Handle incoming message
    pub fn on_message(&mut self, message: Message) -> Vec<Message> {
        match message {
            Message::AppendEntries(args) => self.handle_append_entries(args),
            Message::RequestVote(args) => self.handle_request_vote(args),
            Message::ClientCommand { .. } => {
                if self.state.is_leader() {
                    // In real implementation, would add to log and replicate
                    Vec::new()
                } else {
                    // Redirect to leader
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }

    /// Handle AppendEntries RPC (as follower)
    fn handle_append_entries(&mut self, args: AppendEntriesArgs) -> Vec<Message> {
        let mut responses = Vec::new();

        // Reset election timer on valid RPC from leader
        if args.term >= self.state.persistent.current_term {
            if self.state.role != Role::Follower {
                self.become_follower(args.term);
            }
            self.state.election_remaining = self.state.election_timeout;
            self.state.leader_id = Some(args.leader_id);

            // Consistency check
            let prev_log_exists = args.prev_log_index == 0 ||
                (args.prev_log_index as usize <= self.state.persistent.log.len() &&
                 self.state.persistent.log[(args.prev_log_index as usize) - 1].term == args.prev_log_term);

            if !prev_log_exists {
                // Reject due to log inconsistency
                responses.push(Message::AppendEntriesResult(AppendEntriesResult::failure(args.term)));
                return responses;
            }

            // Append new entries (overwriting conflicting entries)
            if !args.entries.is_empty() {
                let mut log = &mut self.state.persistent.log;
                let start_index = args.prev_log_index as usize;
                let existing_len = log.len();

                if start_index < existing_len {
                    // Truncate conflicting entries
                    log.truncate(start_index);
                }

                // Append new entries
                for mut entry in args.entries {
                    entry.index = log.len() as u64 + 1;
                    log.push(entry);
                }

                self.save_persistent_state();
            }

            // Update commit index
            if args.leader_commit > self.state.volatile.commit_index {
                let new_commit = std::cmp::min(
                    args.leader_commit,
                    args.prev_log_index + args.entries.len() as u64,
                );
                self.state.volatile.commit_index = new_commit;
                self.apply_committed_entries();
            }

            responses.push(Message::AppendEntriesResult(AppendEntriesResult::success(
                self.state.persistent.current_term,
                self.state.persistent.log.len() as u64,
            )));
        } else if args.term > self.state.persistent.current_term {
            // Leader is from newer term, convert to follower
            self.become_follower(args.term);
            responses.push(Message::AppendEntriesResult(AppendEntriesResult::failure(args.term)));
        } else {
            responses.push(Message::AppendEntriesResult(AppendEntriesResult::failure(
                self.state.persistent.current_term,
            )));
        }

        responses
    }

    /// Handle RequestVote RPC (as follower)
    fn handle_request_vote(&mut self, args: RequestVoteArgs) -> Vec<Message> {
        let mut vote_granted = false;

        if args.term < self.state.persistent.current_term {
            return vec![Message::RequestVoteResult(RequestVoteResult::denied(
                self.state.persistent.current_term,
            ))];
        }

        if args.term > self.state.persistent.current_term {
            self.become_follower(args.term);
        }

        // Check if candidate's log is at least as up-to-date
        let last_log_index = self.state.persistent.log.len() as u64;
        let last_log_term = self.state.persistent.log.last().map(|e| e.term).unwrap_or(0);

        let candidate_log_up_to_date = {
            if args.last_log_term != last_log_term {
                args.last_log_term > last_log_term
            } else {
                args.last_log_index >= last_log_index
            }
        };

        // Grant vote if:
        // 1. Haven't voted for anyone else this term, OR already voted for candidate
        // 2. Candidate's log is at least as up-to-date
        let already_voted = self.state.persistent.voted_for == Some(args.candidate_id);
        let needs_vote = self.state.persistent.voted_for.is_none();

        if (needs_vote || already_voted) && candidate_log_up_to_date {
            self.state.persistent.voted_for = Some(args.candidate_id);
            self.save_persistent_state();
            vote_granted = true;
        }

        vec![Message::RequestVoteResult(RequestVoteResult::new(
            self.state.persistent.current_term,
            vote_granted,
        ))]
    }

    /// Tick simulation - update timers and potentially trigger elections
    pub fn tick(&mut self, delta_nanos: u64, event_queue: &mut EventQueue) -> Vec<Message> {
        let mut messages = Vec::new();

        match self.state.role {
            Role::Follower => {
                self.state.time_since_last_rpc += delta_nanos;

                // Election timeout
                if self.state.time_since_last_rpc >= self.state.election_timeout {
                    self.become_candidate();
                }
            }
            Role::Candidate => {
                self.state.time_since_last_rpc += delta_nanos;

                if self.state.time_since_last_rpc >= self.state.election_timeout {
                    // Start new election
                    self.become_candidate();
                }
            }
            Role::Leader => {
                // Send periodic heartbeats
                self.state.time_since_last_rpc += delta_nanos;
                if self.state.time_since_last_rpc >= self.state.heartbeat_interval {
                    self.send_heartbeats();
                    self.state.time_since_last_rpc = 0;
                }

                // In real implementation, would append no-op entries periodically
            }
        }

        messages
    }

    /// Leader sends heartbeats to all followers
    fn send_heartbeats(&mut self) {
        let prev_log_index = self.state.persistent.log.len() as u64;
        let prev_log_term = if prev_log_index > 0 {
            self.state.persistent.log[(prev_log_index as usize) - 1].term
        } else {
            0
        };

        let args = AppendEntriesArgs {
            term: self.state.persistent.current_term,
            leader_id: self.node_id,
            prev_log_index,
            prev_log_term,
            entries: Vec::new(), // Empty = heartbeat
            leader_commit: self.state.volatile.commit_index,
        };

        // In real implementation, would send to each follower
        // For simulation, messages go through event queue
    }

    /// Apply committed log entries to state machine
    fn apply_committed_entries(&mut self) {
        while self.state.volatile.last_applied < self.state.volatile.commit_index {
            let entry_index = (self.state.volatile.last_applied + 1) as usize - 1;
            if entry_index < self.state.persistent.log.len() {
                let entry = &self.state.persistent.log[entry_index];
                self.state_machine.apply(entry);
                self.state.volatile.last_applied += 1;
            } else {
                break;
            }
        }
    }

    /// Save persistent state to storage
    fn save_persistent_state(&self) {
        self.storage.save_state(&self.state.persistent);
        self.storage.save_log(&self.state.persistent.log);
    }
}

impl System for RaftNode {
    fn name(&self) -> &'static str {
        "RaftNode"
    }

    fn required_components(&self) -> &'static [TypeId] {
        &[TypeId::of::<RaftNode>()]
    }

    fn update(
        &mut self,
        entities: &nexus_core::entity::EntityManager,
        _components: &nexus_core::system::ComponentStorageMap,
        _time: &SimulationTime,
        event_queue: &mut EventQueue,
    ) {
        // Process pending messages from event queue
        // In full implementation would pull from queue

        // Tick simulation
        // For now, using fixed delta
        let delta = 1_000; // 1 microsecond
        let _messages = self.tick(delta, event_queue);
    }
}

impl Component for RaftNode {
    fn name() -> &'static str {
        "RaftNode"
    }
}
