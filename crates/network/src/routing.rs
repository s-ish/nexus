use super::{node::NodeId, topology::NetworkTopology};

/// Router that computes paths through the network
#[derive(Debug, Clone)]
pub struct Router {
    /// Routing table: destination -> (next_hop, link_id, cost)
    pub routing_table: std::collections::HashMap<NodeId, (NodeId, u64, u64)>,
    /// Distance to each node (for Dijkstra)
    distances: std::collections::HashMap<NodeId, u64>,
    /// Previous hop in shortest path
    previous: std::collections::HashMap<NodeId, NodeId>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            routing_table: std::collections::HashMap::new(),
            distances: std::collections::HashMap::new(),
            previous: std::collections::HashMap::new(),
        }
    }

    /// Run Dijkstra's algorithm to compute all shortest paths
    pub fn compute_routes(&mut self, topology: &NetworkTopology, source: NodeId) {
        use std::collections::BinaryHeap;
        use std::cmp::Reverse;

        // Reset state
        self.distances.clear();
        self.previous.clear();
        self.routing_table.clear();

        // Initialize distances
        for (&node_id, _) in topology.nodes.iter() {
            self.distances.insert(node_id, u64::MAX);
        }
        self.distances.insert(source, 0);

        // Priority queue: (distance, node)
        let mut pq = BinaryHeap::new();
        pq.push(Reverse((0, source)));

        while let Some(Reverse((dist, current))) = pq.pop() {
            let current_dist = self.distances.get(&current).copied().unwrap_or(u64::MAX);
            if dist > current_dist {
                continue;
            }

            // For each neighbor
            if let Some(neighbors) = topology.adjacency.get(&current) {
                for &(neighbor, link_id) in neighbors {
                    let link = match topology.links.iter().find(|l| l.id == link_id) {
                        Some(l) => l,
                        None => continue,
                    };

                    if !link.is_up {
                        continue;
                    }

                    // Edge weight = latency
                    let edge_weight = link.config.latency_us;
                    let new_dist = dist.saturating_add(edge_weight);

                    let neighbor_dist = self.distances.get(&neighbor).copied().unwrap_or(u64::MAX);
                    if new_dist < neighbor_dist {
                        self.distances.insert(neighbor, new_dist);
                        self.previous.insert(neighbor, current);

                        // Build routing table entry
                        let next_hop = if neighbor == source {
                            neighbor // Direct connection to source (shouldn't happen)
                        } else {
                            // Trace back to find next hop from source
                            let mut hop = neighbor;
                            while let Some(prev) = self.previous.get(&hop) {
                                if *prev == source {
                                    break;
                                }
                                hop = *prev;
                            }
                            hop
                        };

                        self.routing_table.insert(neighbor, (next_hop, link_id, new_dist));
                        pq.push(Reverse((new_dist, neighbor)));
                    }
                }
            }
        }
    }

    /// Get next hop for a destination
    pub fn next_hop(&self, destination: NodeId) -> Option<&(NodeId, u64, u64)> {
        self.routing_table.get(&destination)
    }

    /// Get distance (latency) to destination
    pub fn latency_to(&self, destination: NodeId) -> Option<u64> {
        self.routing_table.get(&destination).map(|(_, _, cost)| *cost)
    }

    /// Check if a route exists
    pub fn has_route(&self, destination: NodeId) -> bool {
        self.routing_table.contains_key(&destination)
    }

    /// Get all learned routes
    pub fn routes(&self) -> impl Iterator<Item = (NodeId, &(NodeId, u64, u64))> {
        self.routing_table.iter()
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

/// Route between two nodes
#[derive(Debug, Clone)]
pub struct Route {
    /// Source node
    pub source: NodeId,
    /// Destination node
    pub destination: NodeId,
    /// Sequence of hops (including source and destination)
    pub hops: Vec<NodeId>,
    /// Total latency in microseconds
    pub total_latency: u64,
    /// Links used
    pub link_ids: Vec<u64>,
}

impl Route {
    pub fn new(source: NodeId, destination: NodeId, hops: Vec<NodeId>, total_latency: u64, link_ids: Vec<u64>) -> Self {
        Self {
            source,
            destination,
            hops,
            total_latency,
            link_ids,
        }
    }
}
