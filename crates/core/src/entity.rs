use std::collections::HashMap;

/// Unique identifier for entities in the simulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(u64);

impl EntityId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    pub fn index(&self) -> u64 {
        self.0
    }
}

/// Entity manager - handles creation and destruction of entities
#[derive(Debug, Clone)]
pub struct EntityManager {
    next_id: u64,
    alive: HashMap<EntityId, bool>,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            alive: HashMap::new(),
        }
    }

    /// Create a new entity and return its ID
    pub fn create(&mut self) -> EntityId {
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        self.alive.insert(id, true);
        id
    }

    /// Check if an entity is alive
    pub fn is_alive(&self, entity: EntityId) -> bool {
        self.alive.get(&entity).copied().unwrap_or(false)
    }

    /// Destroy an entity
    pub fn destroy(&mut self, entity: EntityId) {
        self.alive.insert(entity, false);
    }

    /// Get all alive entities
    pub fn entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.alive
            .iter()
            .filter(|(_, alive)| **alive)
            .map(|(id, _)| *id)
    }
}

impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}
