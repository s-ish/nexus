use serde::{Deserialize, Serialize};
use std::any::TypeId;
use std::marker::PhantomData;

/// Event types for different kinds of messages in the simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    /// A component was added to an entity
    ComponentAdded {
        entity: entity::EntityId,
        component_type: String,
    },
    /// A component was removed from an entity
    ComponentRemoved {
        entity: entity::EntityId,
        component_type: String,
    },
    /// Custom event with serialized data
    Custom {
        event_type: String,
        #[serde(skip)]
        data: EventData,
    },
}

/// Type-erased event data container
#[derive(Debug, Clone)]
pub enum EventData {
    /// Empty data
    None,
    /// String data
    String(String),
    /// JSON-serialized data (simplified for demo)
    Json(String),
}

impl EventData {
    pub fn new<T: 'static>(data: T) -> Self {
        // In production, use actual JSON serialization
        Self::Json(format!("{:?}", data))
    }
}

/// Event queue for simulation ticks
#[derive(Debug, Clone)]
pub struct EventQueue {
    events: Vec<(u64, Event)>,  // (timestamp, event)
}

impl EventQueue {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Enqueue an event for a specific timestamp
    pub fn enqueue(&mut self, timestamp: u64, event: Event) {
        self.events.push((timestamp, event));
        self.events.sort_by_key(|(t, _)| *t);
    }

    /// Get all events up to and including a timestamp
    pub fn drain_until(&mut self, timestamp: u64) -> Vec<Event> {
        let mut i = 0;
        while i < self.events.len() && self.events[i].0 <= timestamp {
            i += 1;
        }
        let (drained, remaining) = self.events.split_at(i);
        self.events = remaining.to_vec();
        drained.iter().map(|(_, e)| e.clone()).collect()
    }

    /// Peek at the next event timestamp
    pub fn next_timestamp(&self) -> Option<u64> {
        self.events.first().map(|(t, _)| *t)
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}
