use super::{component::ComponentStorage, entity::EntityManager, event::EventQueue, time::SimulationTime};

/// A system processes entities with specific component sets
pub trait System: Send + Sync {
    /// Name of the system for debugging
    fn name(&self) -> &'static str;

    /// Required component types this system operates on
    fn required_components(&self) -> &'static [TypeId];

    /// Update the system with the current state
    fn update(
        &mut self,
        entities: &EntityManager,
        components: &ComponentStorageMap,
        time: &SimulationTime,
        event_queue: &mut EventQueue,
    );
}

/// Map of all component storages indexed by component type ID
pub type ComponentStorageMap = std::collections::HashMap<TypeId, Box<dyn std::any::Any>>;
