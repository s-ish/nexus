use super::{node::NodeId, topology::NetworkTopology};

/// Detects and manages network partitions
#[derive(Debug, Clone)]
pub struct PartitionDetector {
    /// Known partitions (sets of nodes that can communicate)
    partitions: Vec<std::collections::HashSet<NodeId>>,
    /// Recent partition events (for callbacks/notifications)
    event_history: Vec<PartitionEvent>,
    /// Max history size
    max_history: usize,
}

impl PartitionDetector {
    pub fn new(max_history: usize) -> Self {
        Self {
            partitions: Vec::new(),
            event_history: Vec::new(),
            max_history,
        }
    }

    /// Run partition detection algorithm
    /// In a real system, this would use consensus (like the original Raft paper)
    /// For simulation, we'll use a simple flood-fill to find connected components
    pub fn detect_partitions(&mut self, topology: &NetworkTopology) {
        let mut visited = std::collections::HashSet::new();
        let mut new_partitions = Vec::new();

        for (&node_id, _) in topology.nodes.iter() {
            if visited.contains(&node_id) {
                continue;
            }

            // Start a new partition
            let mut partition = std::collections::HashSet::new();
            let mut stack = vec![node_id];

            while let Some(current) = stack.pop() {
                if visited.contains(&current) {
                    continue;
                }
                visited.insert(current);
                partition.insert(current);

                // Add all reachable neighbors
                if let Some(neighbors) = topology.adjacency.get(&current) {
                    for &(neighbor_id, link_id) in neighbors {
                        let link_up = topology
                            .links
                            .iter()
                            .find(|l| l.id == link_id)
                            .map(|l| l.is_up)
                            .unwrap_or(false);

                        if link_up && !visited.contains(&neighbor_id) {
                            stack.push(neighbor_id);
                        }
                    }
                }
            }

            new_partitions.push(partition);
        }

        // Compare with previous partitions to detect changes
        self.detect_changes(&self.partitions, &new_partitions);

        self.partitions = new_partitions;
    }

    /// Detect changes in partition structure
    fn detect_changes(&mut self, old: &[std::collections::HashSet<NodeId>], new: &[std::collections::HashSet<NodeId>]) {
        // Simple diff: find nodes that changed partition membership
        // In production, would emit more structured events

        for partition in new {
            for &node_id in partition {
                let old_partition_num = old.iter()
                    .position(|p| p.contains(&node_id));

                let still_connected = old_partition_num
                    .map(|i| {
                        let old_part = &old[i];
                        // Check if all nodes in old partition are still connected
                        for &other in partition {
                            if !old_part.contains(&other) {
                                return false;
                            }
                        }
                        true
                    })
                    .unwrap_or(false);

                if !still_connected {
                    self.record_event(PartitionEvent {
                        node_id,
                        old_partition_id: old_partition_num.unwrap_or(usize::MAX),
                        new_partition_id: self.partitions.iter().position(|p| p.contains(&node_id)).unwrap_or(usize::MAX),
                        event_type: PartitionEventType::PartitionChanged,
                    });
                }
            }
        }
    }

    /// Record a partition event
    fn record_event(&mut self, event: PartitionEvent) {
        self.event_history.push(event);
        if self.event_history.len() > self.max_history {
            self.event_history.remove(0);
        }
    }

    /// Get current partitions
    pub fn partitions(&self) -> &[std::collections::HashSet<NodeId>] {
        &self.partitions
    }

    /// Get event history
    pub fn event_history(&self) -> &[PartitionEvent] {
        &self.event_history
    }

    /// Get the partition size distribution
    pub fn partition_sizes(&self) -> Vec<usize> {
        self.partitions.iter().map(|p| p.len()).collect()
    }

    /// Check if the network is fully partitioned
    pub fn is_fully_partitioned(&self) -> bool {
        self.partitions.len() > 1
    }

    /// Get largest partition size
    pub fn largest_partition_size(&self) -> usize {
        self.partitions.iter().map(|p| p.len()).max().unwrap_or(0)
    }
}

/// Partition event types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PartitionEventType {
    /// Node became isolated
    NodeIsolated,
    /// Node rejoined a partition
    NodeRejoined,
    /// Partition structure changed
    PartitionChanged,
    /// Network fully partitioned
    NetworkPartitioned,
    /// Network healed (single partition)
    NetworkHealed,
}

/// A specific partition event
#[derive(Debug, Clone)]
pub struct PartitionEvent {
    pub node_id: NodeId,
    pub old_partition_id: usize,
    pub new_partition_id: usize,
    pub event_type: PartitionEventType,
}
