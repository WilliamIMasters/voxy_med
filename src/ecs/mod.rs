use std::{any::TypeId, cell::{Ref, RefMut}, collections::HashMap};

use crate::ecs::{component::Component, entity::{Entity, EntityManager}, resource::ResourceMap, storage::ComponentStore};

pub mod entity;
pub mod component;
pub mod basic_components;
pub mod storage;
pub mod resource;

#[cfg(test)]
mod tests {
    mod basic;
}

pub struct Ecs {
    pub entities: EntityManager,
    pub components: ComponentStore,
    pub resources: ResourceMap,
}

impl Ecs {
    pub fn new() -> Self {
        Self {
            entities: EntityManager::new(),
            components: ComponentStore::new(),
            resources: ResourceMap::new(),
        }
    }

    // ---- Entities ----
    pub fn create_entity(&mut self) -> Entity {
        self.entities.spawn()
    }
    pub fn spawn(&mut self) -> Entity {
        self.entities.spawn()
    }

    // ---- Components ----
    pub fn add_component<T: Component>(&mut self, entity: Entity, component: T) {
        self.components.add_component::<T>(entity, component);
    }

    pub fn get_component<T: Component>(&self, entity: Entity) -> Option<Ref<T>> {
        self.components.get_component::<T>(entity)
    }

    pub fn get_component_mut<T: Component>(&mut self, entity: Entity) -> Option<RefMut<T>> {
        self.components.get_component_mut::<T>(entity)
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) {
        self.components.remove_component::<T>(entity)
    }

    pub fn first_entity_with<T: Component>(&self) -> Option<Entity> {
        self.components.first_entity_with::<T>()
    }

    // ---- Resources ----
    pub fn insert_resource<T: 'static>(&mut self, value: T) {
        self.resources.insert::<T>(value);
    }

    pub fn get_resource<T: 'static>(&self) -> Option<&T> {
        self.resources.get::<T>()
    }

    pub fn get_resource_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.resources.get_mut::<T>()
    }

    /// Borrow-splitting helper:
    /// lets you get (&Resources, &mut Components) without borrow checker pain.
    pub fn split(&mut self) -> (&ResourceMap, &mut ComponentStore) {
        (&self.resources, &mut self.components)
    }
}