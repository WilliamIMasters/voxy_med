use std::{any::{Any, TypeId}, collections::HashMap};

use crate::ecs::{component::Component, entity::Entity};

struct Storage<T: Component> {
    data: Vec<Option<T>>,
}

impl<T: Component> Storage<T> {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn ensure_len(&mut self, idx: usize) {
        if self.data.len() <= idx {
            self.data.resize(idx + 1, None);
        }
    }

    fn set(&mut self, entity: Entity, value: T) {
        let idx = entity.0 as usize;
        self.ensure_len(idx);
        self.data[idx] = Some(value);
    }

    fn get(&self, entity: Entity) -> Option<&T> {
        self.data.get(entity.0 as usize).and_then(|o| o.as_ref())
    }

    fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        self.data
            .get_mut(entity.0 as usize)
            .and_then(|o| o.as_mut())
    }

    fn remove(&mut self, entity: Entity) {
        let idx = entity.0 as usize;
        if let Some(slot) = self.data.get_mut(idx) {
            *slot = None;
        }
    }

    fn first_entity_with(&self) -> Option<Entity> {
        for (idx, slot) in self.data.iter().enumerate() {
            if slot.is_some() {
                return Some(Entity(idx as u32));
            }
        }
        None
    }
}

trait AnyComponentStorage {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Component> AnyComponentStorage for Storage<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// ----------------------
/// All component storages
/// ----------------------
pub struct ComponentStore {
    map: HashMap<TypeId, Box<dyn AnyComponentStorage>>,
}

impl ComponentStore {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn ensure_storage<T: Component>(&mut self) -> &mut Storage<T> {
        let type_id = TypeId::of::<T>();

        if !self.map.contains_key(&type_id) {
            self.map
                .insert(type_id, Box::new(Storage::<T>::new()) as Box<dyn AnyComponentStorage>);
        }

        self.map
            .get_mut(&type_id)
            .unwrap()
            .as_any_mut()
            .downcast_mut::<Storage<T>>()
            .unwrap()
    }

    fn storage<T: Component>(&self) -> Option<&Storage<T>> {
        self.map
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<Storage<T>>())
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut Storage<T>> {
        self.map
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<Storage<T>>())
    }

    pub fn add_component<T: Component>(&mut self, entity: Entity, component: T) {
        let storage = self.ensure_storage::<T>();
        storage.set(entity, component);
    }

    pub fn get_component<T: Component>(&self, entity: Entity) -> Option<&T> {
        self.storage::<T>()?.get(entity)
    }

    pub fn get_component_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        self.storage_mut::<T>()?.get_mut(entity)
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) {
        if let Some(storage) = self.storage_mut::<T>() {
            storage.remove(entity);
        }
    }

    pub fn first_entity_with<T: Component>(&self) -> Option<Entity> {
        self.storage::<T>()?.first_entity_with()
    }
}