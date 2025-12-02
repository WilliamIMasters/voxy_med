use std::{any::TypeId, collections::HashMap};

use crate::ecs::{
    component::{Component, Storage},
    entity::Entity,
};

pub mod component;
pub mod entity;
pub mod system;

pub mod components;

mod tests;

pub struct Ecs {
    //pub entities: Vec<entity::Entity>,
    next_entity_id: u32,
    storages: HashMap<TypeId, Box<dyn component::ComponentStorage>>,
    //pub systems: Vec<Box<dyn system::System>>,
}

impl Ecs {
    pub fn new() -> Self {
        Ecs {
            next_entity_id: 1,
            storages: HashMap::new(),
        }
    }

    pub fn create_entity(&mut self) -> entity::Entity {
        let entity = entity::Entity(self.next_entity_id);
        self.next_entity_id += 1;

        for storage in self.storages.values_mut() {
            let any_storage = storage.as_any_mut();
            if let Some(typed_storage) = any_storage.downcast_mut::<component::Storage<()>>() {
                typed_storage.data.push(None);
            }
        }

        entity
    }

    pub fn add_component<T: Component>(&mut self, entity: Entity, component: T) {
        let type_id = TypeId::of::<T>();

        // Create storage if missing
        if !self.storages.contains_key(&type_id) {
            self.storages.insert(type_id, Box::new(Storage::<T>::new()));
        }

        // Access the storage
        let storage = self
            .storages
            .get_mut(&type_id)
            .unwrap()
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .unwrap();

        // Ensure vector is long enough
        let idx = entity.0 as usize;
        if storage.data.len() <= idx {
            storage.data.resize(idx + 1, None);
        }

        storage.data[idx] = Some(component);
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) {
        let type_id = TypeId::of::<T>();

        if let Some(storage) = self.storages.get_mut(&type_id) {
            if let Some(typed_storage) = storage
                .as_any_mut()
                .downcast_mut::<Storage<T>>()
            {
                let idx = entity.0 as usize;
                if idx < typed_storage.data.len() {
                    typed_storage.data[idx] = None;
                }
            }
        }
    }

    pub fn get_component<T: Component>(&self, entity: Entity) -> Option<&T> {
        let storage = self
            .storages
            .get(&TypeId::of::<T>())?
            .as_any()
            .downcast_ref::<Storage<T>>()?;

        storage.data.get(entity.0 as usize)?.as_ref()
    }

    pub fn get_component_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        let storage = self
            .storages
            .get_mut(&TypeId::of::<T>())?
            .as_any_mut()
            .downcast_mut::<Storage<T>>()?;

        storage.data.get_mut(entity.0 as usize)?.as_mut()
    }
}
