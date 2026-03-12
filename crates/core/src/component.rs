use serde::{Deserialize, Serialize};

/// A component is data attached to an entity
/// Components are plain data structures with no behavior
pub trait Component: Send + Sync + 'static {
    fn name() -> &'static str;
}

/// Marker trait for components that can be serialized/deserialized
pub trait NetworkComponent: Component + Serialize + Deserialize {}

/// Storage for component data - archetype-based for cache efficiency
#[derive(Debug, Clone)]
pub struct ComponentStorage<T: Component> {
    data: std::collections::HashMap<entity::EntityId, T>,
}

impl<T: Component> ComponentStorage<T> {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn insert(&mut self, entity: entity::EntityId, component: T) {
        self.data.insert(entity, component);
    }

    pub fn get(&self, entity: entity::EntityId) -> Option<&T> {
        self.data.get(&entity)
    }

    pub fn get_mut(&mut self, entity: entity::EntityId) -> Option<&mut T> {
        self.data.get_mut(&entity)
    }

    pub fn remove(&mut self, entity: entity::EntityId) -> Option<T> {
        self.data.remove(&entity)
    }

    pub fn contains(&self, entity: entity::EntityId) -> bool {
        self.data.contains_key(&entity)
    }

    pub fn entities(&self) -> impl Iterator<Item = entity::EntityId> + '_ {
        self.data.keys().copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&entity::EntityId, &T)> + '_ {
        self.data.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&entity::EntityId, &mut T)> + '_ {
        self.data.iter_mut()
    }
}

impl<T: Component> Default for ComponentStorage<T> {
    fn default() -> Self {
        Self::new()
    }
}
