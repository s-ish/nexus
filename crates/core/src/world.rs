use super::{
    component::ComponentStorage,
    entity::EntityManager,
    event::{Event, EventQueue},
    system::System,
    time::SimulationTime,
};
use std::any::TypeId;
use std::collections::HashMap;

/// The main world that holds all simulation state
pub struct World {
    entities: EntityManager,
    components: HashMap<TypeId, Box<dyn std::any::Any>>,
    event_queue: EventQueue,
    time: SimulationTime,
    systems: Vec<Box<dyn System>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: EntityManager::new(),
            components: HashMap::new(),
            event_queue: EventQueue::new(),
            time: SimulationTime::new(),
            systems: Vec::new(),
        }
    }

    /// Create a new entity
    pub fn create_entity(&mut self) -> entity::EntityId {
        self.entities.create()
    }

    /// Destroy an entity and all its components
    pub fn destroy_entity(&mut self, entity: entity::EntityId) {
        self.entities.destroy(entity);
        // Remove all components for this entity
        for storage in self.components.values_mut() {
            if let Some(map) = storage.downcast_mut::<std::collections::HashMap<entity::EntityId, Box<dyn std::any::Any>>>() {
                map.remove(&entity);
            }
        }
    }

    /// Insert a component for an entity
    pub fn insert_component<T: 'static>(&mut self, entity: entity::EntityId, component: T) {
        let type_id = TypeId::of::<T>();
        let storage = self
            .components
            .entry(type_id)
            .or_insert_with(|| Box::new(std::collections::HashMap::<entity::EntityId, T>::new()));

        if let Some(map) = storage.downcast_mut::<std::collections::HashMap<entity::EntityId, T>>() {
            map.insert(entity, component);
        }

        self.event_queue.enqueue(
            self.time.timestamp,
            Event::ComponentAdded {
                entity,
                component_type: std::any::type_name::<T>().to_string(),
            },
        );
    }

    /// Get a component for an entity
    pub fn get_component<T: 'static>(&self, entity: entity::EntityId) -> Option<&T> {
        let type_id = TypeId::of::<T>();
        self.components
            .get(&type_id)
            .and_then(|storage| {
                storage
                    .downcast_ref::<std::collections::HashMap<entity::EntityId, T>>()
            })
            .and_then(|map| map.get(&entity))
    }

    /// Get mutable component
    pub fn get_component_mut<T: 'static>(&mut self, entity: entity::EntityId) -> Option<&mut T> {
        let type_id = TypeId::of::<T>();
        self.components
            .get_mut(&type_id)
            .and_then(|storage| {
                storage
                    .downcast_mut::<std::collections::HashMap<entity::EntityId, T>>()
            })
            .and_then(|map| map.get_mut(&entity))
    }

    /// Remove a component from an entity
    pub fn remove_component<T: 'static>(&mut self, entity: entity::EntityId) -> Option<T> {
        let type_id = TypeId::of::<T>();
        let removed = self
            .components
            .get_mut(&type_id)
            .and_then(|storage| {
                storage
                    .downcast_mut::<std::collections::HashMap<entity::EntityId, T>>()
            })
            .and_then(|map| map.remove(&entity));

        if removed.is_some() {
            self.event_queue.enqueue(
                self.time.timestamp,
                Event::ComponentRemoved {
                    entity,
                    component_type: std::any::type_name::<T>().to_string(),
                },
            );
        }

        removed
    }

    /// Get all entities with a specific component
    pub fn entities_with_component<T: 'static>(&self) -> impl Iterator<Item = entity::EntityId> + '_ {
        let type_id = TypeId::of::<T>();
        self.components
            .get(&type_id)
            .and_then(|storage| {
                storage
                    .downcast_ref::<std::collections::HashMap<entity::EntityId, T>>()
            })
            .map(|map| map.keys().copied())
            .into_iter()
            .flatten()
    }

    /// Get or create component storage
    pub fn component_storage<T: 'static>(&mut self) -> &mut std::collections::HashMap<entity::EntityId, T> {
        let type_id = TypeId::of::<T>();
        let storage = self
            .components
            .entry(type_id)
            .or_insert_with(|| Box::new(std::collections::HashMap::<entity::EntityId, T>::new()));

        storage.downcast_mut::<std::collections::HashMap<entity::EntityId, T>>().unwrap()
    }

    /// Add a system to the world
    pub fn add_system(&mut self, system: Box<dyn System>) {
        self.systems.push(system);
    }

    /// Run one simulation tick
    pub fn tick(&mut self, delta_nanoseconds: u64) {
        // Advance simulation time
        self.time.advance(delta_nanoseconds);

        // Process events up to current time
        let events = self.event_queue.drain_until(self.time.timestamp);

        // Run all systems
        for system in &mut self.systems {
            system.update(&self.entities, &self.components, &self.time, &mut self.event_queue);
        }
    }

    /// Get current simulation time
    pub fn time(&self) -> &SimulationTime {
        &self.time
    }

    /// Get mutable time (for speed control etc)
    pub fn time_mut(&mut self) -> &mut SimulationTime {
        &mut self.time
    }

    /// Enqueue an event
    pub fn enqueue_event(&mut self, timestamp: u64, event: Event) {
        self.event_queue.enqueue(timestamp, event);
    }

    /// Get number of alive entities
    pub fn entity_count(&self) -> usize {
        self.entities.entities().count()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
