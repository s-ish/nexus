use super::{link::Link, node::{NetworkNode, NodeId, NodeConfig, Position}};
use nexus_core::world::World;

/// Complete network topology
pub struct NetworkTopology {
    /// All nodes in the topology
    pub nodes: std::collections::HashMap<NodeId, NetworkNode>,
    /// All links in the topology
    pub links: Vec<Link>,
    /// Adjacency map for routing
    adjacency: std::collections::HashMap<NodeId, Vec<(NodeId, u64)>>, // (neighbor_id, link_index)
    /// Next link ID
    next_link_id: u64,
}

impl NetworkTopology {
    pub fn new() -> Self {
        Self {
            nodes: std::collections::HashMap::new(),
            links: Vec::new(),
            adjacency: std::collections::HashMap::new(),
            next_link_id: 0,
        }
    }

    /// Add a node to the topology
    pub fn add_node(&mut self, config: NodeConfig) -> NodeId {
        let id = NodeId::new(fastrand::u64(0..u64::MAX));
        let node = NetworkNode::new(id, config);
        self.nodes.insert(id, node);
        self.adjacency.insert(id, Vec::new());
        id
    }

    /// Remove a node and all its links
    pub fn remove_node(&mut self, node_id: NodeId) {
        // Remove all links connected to this node
        self.links.retain(|link| link.src != node_id && link.dst != node_id);

        // Update adjacency
        self.nodes.remove(&node_id);
        for (_, neighbors) in self.adjacency.iter_mut() {
            neighbors.retain(|(nid, _)| *nid != node_id);
        }
    }

    /// Add a link between two nodes
    pub fn add_link(&mut self, src: NodeId, dst: NodeId, config: super::link::LinkConfig) -> Result<u64, TopologyError> {
        if !self.nodes.contains_key(&src) {
            return Err(TopologyError::NodeNotFound(src.index()));
        }
        if !self.nodes.contains_key(&dst) {
            return Err(TopologyError::NodeNotFound(dst.index()));
        }

        let link_id = self.next_link_id;
        self.next_link_id += 1;

        let link = Link::new(link_id, src, dst, config);
        self.links.push(link.clone());

        // Update adjacency (bidirectional)
        self.adjacency.entry(src).or_default().push((dst, link_id));
        self.adjacency.entry(dst).or_default().push((src, link_id));

        Ok(link_id)
    }

    /// Remove a link
    pub fn remove_link(&mut self, link_id: u64) {
        if let Some(index) = self.links.iter().position(|l| l.id == link_id) {
            let link = self.links.remove(index);

            // Update adjacency
            if let Some(neighbors) = self.adjacency.get_mut(&link.src) {
                neighbors.retain(|(_, id)| *id != link_id);
            }
            if let Some(neighbors) = self.adjacency.get_mut(&link.dst) {
                neighbors.retain(|(_, id)| *id != link_id);
            }
        }
    }

    /// Get link between two nodes (if any)
    pub fn get_link(&self, src: NodeId, dst: NodeId) -> Option<&Link> {
        self.links.iter().find(|l| (l.src == src && l.dst == dst) || (l.src == dst && l.dst == src))
    }

    /// Get node by ID
    pub fn get_node(&self, node_id: NodeId) -> Option<&NetworkNode> {
        self.nodes.get(&node_id)
    }

    /// Get mutable node
    pub fn get_node_mut(&mut self, node_id: NodeId) -> Option<&mut NetworkNode> {
        self.nodes.get_mut(&node_id)
    }

    /// Get neighbors of a node
    pub fn get_neighbors(&self, node_id: NodeId) -> Vec<(NodeId, &Link)> {
        let mut neighbors = Vec::new();
        if let Some(adj_list) = self.adjacency.get(&node_id) {
            for (neighbor_id, link_id) in adj_list {
                if let Some(link) = self.links.iter().find(|l| l.id == *link_id) {
                    neighbors.push((*neighbor_id, link));
                }
            }
        }
        neighbors
    }

    /// Get all nodes as a flat list
    pub fn nodes_list(&self) -> Vec<&NetworkNode> {
        self.nodes.values().collect()
    }

    /// Get total number of nodes
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Get total number of links
    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// Update link metrics (called by simulation)
    pub fn update_metrics(&mut self) {
        for link in &mut self.links {
            link.update_utilization();
        }
    }
}

/// Builder pattern for creating topologies
pub struct TopologyBuilder {
    topology: NetworkTopology,
}

impl TopologyBuilder {
    pub fn new() -> Self {
        Self {
            topology: NetworkTopology::new(),
        }
    }

    pub fn add_node(mut self, config: NodeConfig) -> Self {
        self.topology.add_node(config);
        self
    }

    pub fn add_link(mut self, src: NodeId, dst: NodeId, config: super::link::LinkConfig) -> Result<Self, TopologyError> {
        self.topology.add_link(src, dst, config)?;
        Ok(self)
    }

    pub fn build(self) -> NetworkTopology {
        self.topology
    }
}

/// Topology errors
#[derive(Debug, Clone)]
pub enum TopologyError {
    NodeNotFound(u64),
    LinkAlreadyExists,
    InvalidConfiguration(String),
}
