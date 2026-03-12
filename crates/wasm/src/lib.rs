//! WASM bindings for Nexus simulation engine
//! Exposes Rust simulation to JavaScript/TypeScript frontend

use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};
use nexus_core::world::World;
use nexus_network::{NetworkTopology, NodeConfig, Position, NodeType, LinkConfig, LinkType, node::NodeId};
use nexus_raft::{RaftNode, RaftState, Role, LogCommand, PersistentStore};
use std::collections::HashMap;

/// Simulation engine instance (singleton for WASM)
#[wasm_bindgen]
pub struct Simulation {
    world: World,
    topology: NetworkTopology,
    /// Entities that are Raft nodes
    raft_nodes: HashMap<u64, RaftNode>,
    /// Running state
    is_running: bool,
}

#[wasm_bindgen]
impl Simulation {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            world: World::new(),
            topology: NetworkTopology::new(),
            raft_nodes: HashMap::new(),
            is_running: false,
        }
    }

    /// Create a new node in the network
    pub fn create_node(&mut self, name: String, x: f64, y: f64, is_raft: bool) -> u64 {
        let node_id = self.topology.add_node(NodeConfig {
            name,
            node_type: if is_raft { NodeType::Router } else { NodeType::Host },
            position: Position::new(x, y),
            is_raft_node: is_raft,
            raft_id: if is_raft {
                Some(fastrand::u64(1..1000))
            } else {
                None
            },
            processing_delay: 100, // 100 µs default
        });

        node_id.index()
    }

    /// Create a link between two nodes
    pub fn create_link(&mut self, src_id: u64, dst_id: u64, link_type: &str, latency_ms: u64, bandwidth_mbps: f64) -> Result<(), JsValue> {
        let src = node::NodeId::new(src_id);
        let dst = node::NodeId::new(dst_id);

        let link_config = LinkConfig {
            link_type: match link_type {
                "wired" => LinkType::Wired,
                "wireless" => LinkType::Wireless,
                "virtual" => LinkType::Virtual,
                _ => LinkType::Wired,
            },
            latency_us: latency_ms * 1000, // Convert to microseconds
            jitter_us: latency_ms * 100,  // 10% jitter
            bandwidth_mbps,
            packet_loss_rate: 0.001, // 0.1% default loss
            mtu: 1500,
        };

        self.topology.add_link(src, dst, link_config)
            .map_err(|e| JsValue::from_str(&format!("{:?}", e)))?;

        Ok(())
    }

    /// Add a Raft node to the cluster
    pub fn add_raft_node(&mut self, node_id: u64) -> Result<(), JsValue> {
        let nid = node::NodeId::new(node_id);

        if !self.topology.nodes.contains_key(&nid) {
            return Err(JsValue::from_str("Node not found in topology"));
        }

        let storage = Box::new(MemoryStore::new());
        let mut raft_node = RaftNode::new(node_id, Vec::new(), storage);
        raft_node.load_from_storage();

        self.raft_nodes.insert(node_id, raft_node);

        Ok(())
    }

    /// Start the simulation
    pub fn start(&mut self) {
        self.is_running = true;
    }

    /// Stop the simulation
    pub fn stop(&mut self) {
        self.is_running = false;
    }

    /// Tick the simulation forward by delta microseconds
    pub fn tick(&mut self, delta_us: u64) -> SimulationSnapshot {
        if !self.is_running {
            return self.get_snapshot();
        }

        // Update simulation time
        let delta_ns = delta_us * 1000;
        self.world.time_mut().advance(delta_ns);

        // Process networking
        self.process_network();

        // Process Raft nodes
        for (_, raft_node) in self.raft_nodes.iter_mut() {
            // In full implementation, would route messages between nodes
            // raft_node.tick(delta_ns, &mut event_queue);
        }

        self.get_snapshot()
    }

    /// Process network packet flow
    fn process_network(&mut self) {
        // Simplified: just update metrics
        self.topology.update_metrics();
    }

    /// Get current simulation state
    pub fn get_snapshot(&self) -> SimulationSnapshot {
        let nodes: Vec<serde_json::Value> = self.topology.nodes.values()
            .map(|node| serde_json::json!({
                "id": node.id.index(),
                "name": node.config.name,
                "position": { "x": node.config.position.x, "y": node.config.position.y },
                "state": format!("{:?}", node.state),
                "is_raft": node.config.is_raft_node,
            }))
            .collect();

        let links: Vec<serde_json::Value> = self.topology.links.iter()
            .map(|link| serde_json::json!({
                "id": link.id,
                "src": link.src.index(),
                "dst": link.dst.index(),
                "utilization": link.metrics.utilization,
                "is_up": link.is_up,
            }))
            .collect();

        let raft_states: Vec<serde_json::Value> = self.raft_nodes.values()
            .map(|node| serde_json::json!({
                "node_id": node.node_id,
                "role": format!("{:?}", node.state.role),
                "term": node.state.persistent.current_term,
                "leader_id": node.state.leader_id,
                "log_len": node.state.persistent.log.len(),
            }))
            .collect();

        SimulationSnapshot {
            nodes,
            links,
            raft_states,
            timestamp: self.world.time().timestamp,
            is_running: self.is_running,
        }
    }

    /// Set speed multiplier (1.0 = real-time)
    pub fn set_speed(&mut self, speed: f64) {
        self.world.time_mut().set_speed(speed);
    }

    /// Get cluster membership
    pub fn get_cluster_members(&self) -> Vec<u64> {
        self.topology.nodes.values()
            .filter(|n| n.config.is_raft_node)
            .filter_map(|n| n.config.raft_id)
            .collect()
    }
}

/// Snapshot of simulation state for UI rendering
#[derive(Serialize, Deserialize)]
pub struct SimulationSnapshot {
    pub nodes: Vec<serde_json::Value>,
    pub links: Vec<serde_json::Value>,
    pub raft_states: Vec<serde_json::Value>,
    pub timestamp: u64,
    pub is_running: bool,
}

/// In-memory persistent store for Raft (for demo; production would be durable)
struct MemoryStore {
    state: Option<crate::raft::state::PersistentState>,
    log: Vec<crate::raft::log::LogEntry>,
}

impl MemoryStore {
    fn new() -> Self {
        Self {
            state: None,
            log: Vec::new(),
        }
    }
}

impl PersistentStore for MemoryStore {
    fn save_state(&self, state: &crate::raft::state::PersistentState) {
        // In-memory only
    }

    fn load_state(&self) -> Option<crate::raft::state::PersistentState> {
        self.state.clone()
    }

    fn save_log(&self, log: &[crate::raft::log::LogEntry]) {
        // In-memory only
    }

    fn load_log(&self) -> Vec<crate::raft::log::LogEntry> {
        self.log.clone()
    }
}

/// Re-export types for TypeScript bindings
#[wasm_bindgen]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
