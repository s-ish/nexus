use std::time::{Duration, Instant};

/// Simulation time with both wall-clock and simulation time
#[derive(Debug, Clone, Copy)]
pub struct SimulationTime {
    /// Current simulation timestamp (nanoseconds)
    pub timestamp: u64,
    /// Real time when simulation started
    pub start_time: Instant,
    /// Simulation speed multiplier (1.0 = real-time)
    pub speed: f64,
}

impl SimulationTime {
    pub fn new() -> Self {
        Self {
            timestamp: 0,
            start_time: Instant::now(),
            speed: 1.0,
        }
    }

    /// Advance simulation time by nanoseconds
    pub fn advance(&mut self, nanoseconds: u64) {
        self.timestamp += nanoseconds;
    }

    /// Get elapsed real time in nanoseconds
    pub fn real_elapsed_ns(&self) -> u64 {
        self.start_time.elapsed().as_nanos() as u64
    }

    /// Set simulation speed
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed.max(0.0);
    }

    /// Convert simulation time to real time delay
    pub fn sim_to_real(&self, sim_ns: u64) -> Duration {
        let real_ns = (sim_ns as f64 / self.speed) as u128;
        Duration::from_nanos(real_ns as u64)
    }

    /// Convert real time to simulation time
    pub fn real_to_sim(&self, real_ns: u64) -> u64 {
        (real_ns as f64 * self.speed) as u64
    }
}

impl Default for SimulationTime {
    fn default() -> Self {
        Self::new()
    }
}
