use serde::{Deserialize, Serialize};

/// Network link between two nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    /// Link ID
    pub id: u64,
    /// Source node
    pub src: node::NodeId,
    /// Destination node
    pub dst: node::NodeId,
    /// Link configuration (static)
    pub config: LinkConfig,
    /// Current link metrics (dynamic)
    pub metrics: LinkMetrics,
    /// Is the link up?
    pub is_up: bool,
}

/// Link configuration (static properties)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkConfig {
    /// Link type
    pub link_type: LinkType,
    /// Base latency (microseconds)
    pub latency_us: u64,
    /// Base latency variation (jitter)
    pub jitter_us: u64,
    /// Bandwidth in Mbps
    pub bandwidth_mbps: f64,
    /// Packet loss rate (0.0 - 1.0)
    pub packet_loss_rate: f64,
    /// MTU in bytes
    pub mtu: usize,
}

/// Link type
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum LinkType {
    /// Wired connection (Ethernet, fiber)
    Wired,
    /// Wireless (WiFi, cellular)
    Wireless,
    /// Virtual link (VXLAN, etc)
    Virtual,
}

/// Current link metrics (simulated)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkMetrics {
    /// Current queued packets
    pub queue_depth: usize,
    /// Queue capacity
    pub queue_capacity: usize,
    /// Current utilization percentage (0.0 - 1.0)
    pub utilization: f64,
    /// Packets sent total
    pub packets_sent: u64,
    /// Packets received total
    pub packets_received: u64,
    /// Packets dropped total
    pub packets_dropped: u64,
    /// Total latency accumulated (microseconds)
    pub total_latency_us: u64,
}

impl Link {
    pub fn new(id: u64, src: node::NodeId, dst: node::NodeId, config: LinkConfig) -> Self {
        Self {
            id,
            src,
            dst,
            config,
            metrics: LinkMetrics {
                queue_depth: 0,
                queue_capacity: 1000, // Default queue size
                utilization: 0.0,
                packets_sent: 0,
                packets_received: 0,
                packets_dropped: 0,
                total_latency_us: 0,
            },
            is_up: true,
        }
    }

    /// Calculate transmission delay for a packet
    pub fn transmission_delay(&self, packet_size: usize) -> u64 {
        if !self.is_up {
            return u64::MAX;
        }

        // Calculate bandwidth delay (bytes to bits, then to microseconds)
        let bits = packet_size as f64 * 8.0;
        let bandwidth_bps = self.config.bandwidth_mbps * 1e6;
        let bandwidth_delay_us = (bits / bandwidth_bps * 1e6) as u64;

        // Add jitter
        let jitter = if self.config.jitter_us > 0 {
            fastrand::u64(0..self.config.jitter_us)
        } else {
            0
        };

        self.config.latency_us + bandwidth_delay_us + jitter
    }

    /// Queue a packet for transmission
    pub fn queue_packet(&mut self, packet: &node::Packet) -> Result<(), PacketError> {
        if !self.is_up {
            return Err(node::PacketError::LinkDown);
        }

        if self.metrics.queue_depth >= self.metrics.queue_capacity {
            self.metrics.packets_dropped += 1;
            return Err(node::PacketError::BufferOverflow);
        }

        // Check packet size against MTU
        if packet.size > self.config.mtu {
            // Fragment or drop
            self.metrics.packets_dropped += 1;
            return Err(node::PacketError::BufferOverflow);
        }

        // Packet loss simulation
        if fastrand::f64() < self.config.packet_loss_rate {
            self.metrics.packets_dropped += 1;
            return Err(node::PacketError::BufferOverflow);
        }

        self.metrics.queue_depth += 1;
        Ok(())
    }

    /// Dequeue a packet (called when transmission completes)
    pub fn dequeue_packet(&mut self) {
        if self.metrics.queue_depth > 0 {
            self.metrics.queue_depth -= 1;
        }
    }

    /// Update utilization based on queue depth
    pub fn update_utilization(&mut self) {
        let queue_factor = self.metrics.queue_depth as f64 / self.metrics.queue_capacity as f64;
        self.metrics.utilization = queue_factor.max(0.0).min(1.0);
    }

    pub fn is_congested(&self, threshold: f64) -> bool {
        self.metrics.utilization > threshold
    }
}
