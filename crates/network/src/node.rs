use serde::{Deserialize, Serialize};
use nexus_core::component::Component;

/// Unique identifier for network nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

impl NodeId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    pub fn index(&self) -> u64 {
        self.0
    }
}

/// Network node configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConfig {
    /// Display name
    pub name: String,
    /// Node type (host, router, switch)
    pub node_type: NodeType,
    /// Geographical position (for visualization)
    pub position: Position,
    /// Is this node a Raft participant?
    pub is_raft_node: bool,
    /// Node's Raft ID (if is_raft_node)
    pub raft_id: Option<u64>,
    /// Processing delay in microseconds
    pub processing_delay: u64,
}

/// Node types
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum NodeType {
    /// Regular host (runs applications)
    Host,
    /// Router (forwards packets)
    Router,
    /// Switch (layer 2 forwarding)
    Switch,
}

/// 2D position
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

impl Position {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance(&self, other: &Self) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

/// Dynamic node state during simulation
#[derive(Debug, Clone)]
pub struct NetworkNode {
    /// Node ID
    pub id: NodeId,
    /// Configuration (static)
    pub config: NodeConfig,
    /// Current state (alive, failed, partitioned)
    pub state: NodeState,
    /// Queued packets waiting to be sent
    pub output_queue: Vec<Packet>,
    /// Received packets (for diagnostics)
    pub received_packets: Vec<Packet>,
    /// Buffer size (bytes)
    pub buffer_size: usize,
}

/// Node operational state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NodeState {
    /// Fully operational
    Active,
    /// Node has failed (crashed)
    Failed,
    /// Node can only receive, not send (ingress partition)
    IngressPartitioned,
    /// Node can only send, not receive (egress partition)
    EgressPartitioned,
}

impl NetworkNode {
    pub fn new(id: NodeId, config: NodeConfig) -> Self {
        Self {
            id,
            config,
            state: NodeState::Active,
            output_queue: Vec::new(),
            received_packets: Vec::new(),
            buffer_size: 1024 * 1024, // 1MB default
        }
    }

    /// Check if node can send packets
    pub fn can_send(&self) -> bool {
        matches!(self.state, NodeState::Active | NodeState::EgressPartitioned)
    }

    /// Check if node can receive packets
    pub fn can_receive(&self) -> bool {
        matches!(self.state, NodeState::Active | NodeState::IngressPartitioned)
    }

    /// Queue a packet for transmission
    pub fn queue_packet(&mut self, packet: Packet) -> Result<(), PacketError> {
        if self.output_queue.len() >= self.buffer_size {
            return Err(PacketError::BufferOverflow);
        }
        self.output_queue.push(packet);
        Ok(())
    }

    /// Process all queued packets (called by network simulation)
    pub fn flush_queue(&mut self) -> Vec<Packet> {
        let mut sent = Vec::new();
        std::mem::swap(&mut self.output_queue, &mut sent);
        sent
    }
}

/// Network packet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    /// Unique packet ID
    pub id: u64,
    /// Source node
    pub src: NodeId,
    /// Destination node
    pub dst: NodeId,
    /// Payload size in bytes
    pub size: usize,
    /// Creation timestamp (simulation ticks)
    pub created_at: u64,
    /// Priority (lower = higher priority)
    pub priority: u8,
    /// Actual payload data (for simulation purposes)
    pub payload: PacketPayload,
}

/// Packet payload types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PacketPayload {
    /// Raft consensus message
    RaftMessage(Vec<u8>),
    /// HTTP request/response
    Http(Vec<u8>),
    /// Custom application data
    Custom(Vec<u8>),
    /// Heartbeat/ping
    Ping,
    /// Data packet
    Data(Vec<u8>),
}

impl Packet {
    pub fn new_raft(src: NodeId, dst: NodeId, data: Vec<u8>) -> Self {
        Self {
            id: fastrand::u64(0..u64::MAX),
            src,
            dst,
            size: data.len(),
            created_at: 0,
            priority: 1,
            payload: PacketPayload::RaftMessage(data),
        }
    }
}

/// Packet error types
#[derive(Debug, Clone)]
pub enum PacketError {
    BufferOverflow,
    NodeUnreachable,
    LinkDown,
}

impl Component for NetworkNode {
    fn name() -> &'static str {
        "NetworkNode"
    }
}
