//! Network topology simulation for distributed systems
//!
//! Models:
//! - Network nodes (hosts, routers, switches)
//! - Links (wired, wireless, simulated latency/bandwidth)
//! - Routing (static, OSPF-like)
//! - Partitions and failures

pub mod link;
pub mod node;
pub mod topology;
pub mod routing;
pub mod partition;

pub use link::{Link, LinkConfig, LinkMetrics};
pub use node::{NetworkNode, NodeConfig};
pub use topology::{NetworkTopology, TopologyBuilder};
pub use routing::{Router, Route};
pub use partition::{PartitionDetector, PartitionEvent};
