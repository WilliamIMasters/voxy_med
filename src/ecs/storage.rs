use std::{
    any::{Any, TypeId},
    cell::{Ref, RefCell, RefMut},
    collections::HashMap,
};

use crate::ecs::{component::Component, entity::Entity};

/// -----------------------------------------
/// Storage<T> now uses interior mutability.
/// -----------------------------------------
pub struct Storage<T: Component> {
    pub data: RefCell<Vec<Option<T>>>,
}

impl<T: Component> Storage<T> {
    fn new() -> Self {
        Self { data: RefCell::new(Vec::new()) }
    }

    fn ensure_len(&self, idx: usize) {
        let mut data = self.data.borrow_mut();
        if data.len() <= idx {
            data.resize(idx + 1, None);
        }
    }

    fn set(&self, entity: Entity, value: T) {
        let idx = entity.0 as usize;
        self.ensure_len(idx);
        self.data.borrow_mut()[idx] = Some(value);
    }

    fn get(&'_ self, entity: Entity) -> Option<Ref<'_, T>> {
        let idx = entity.0 as usize;
        Ref::filter_map(self.data.borrow(), |data| data.get(idx).and_then(|o| o.as_ref())).ok()
    }

    fn get_mut(&'_ self, entity: Entity) -> Option<RefMut<'_, T>> {
        let idx = entity.0 as usize;
        RefMut::filter_map(self.data.borrow_mut(), |data| data.get_mut(idx).and_then(|o| o.as_mut())).ok()
    }

    fn remove(&self, entity: Entity) {
        let idx = entity.0 as usize;
        if let Some(slot) = self.data.borrow_mut().get_mut(idx) {
            *slot = None;
        }
    }

    fn first_entity_with(&self) -> Option<Entity> {
        let data = self.data.borrow();
        for (idx, slot) in data.iter().enumerate() {
            if slot.is_some() {
                return Some(Entity(idx as u32));
            }
        }
        None
    }
}

/// ------------------------------
/// Trait object support
/// ------------------------------
trait AnyComponentStorage {
    fn as_any(&self) -> &dyn Any;
}

impl<T: Component> AnyComponentStorage for Storage<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// -----------------------------------
/// ComponentStore: holds all storages
/// -----------------------------------
pub struct ComponentStore {
    map: HashMap<TypeId, Box<dyn AnyComponentStorage>>,
}

impl ComponentStore {
    pub fn new() -> Self {
        Self { map: HashMap::new() }
    }

    /// Ensure a storage exists (create if missing).
    fn ensure_storage<T: Component>(&mut self) -> &Storage<T> {
        let type_id = TypeId::of::<T>();

        if !self.map.contains_key(&type_id) {
            self.map.insert(type_id, Box::new(Storage::<T>::new()));
        }

        self.map.get(&type_id)
            .unwrap()
            .as_any()
            .downcast_ref::<Storage<T>>()
            .unwrap()
    }

    pub fn storage<T: Component>(&self) -> Option<&Storage<T>> {
        self.map
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<Storage<T>>())
    }

    pub fn add_component<T: Component>(&mut self, entity: Entity, component: T) {
        let storage = self.ensure_storage::<T>();
        storage.set(entity, component);
    }

    pub fn get_component<T: Component>(&'_ self, entity: Entity) -> Option<Ref<'_, T>> {
        self.storage::<T>()?.get(entity)
    }

    pub fn get_component_mut<T: Component>(&'_ self, entity: Entity) -> Option<RefMut<'_, T>> {
        self.storage::<T>()?.get_mut(entity)
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) {
        if let Some(storage) = self.storage::<T>() {
            storage.remove(entity);
        }
    }

    pub fn first_entity_with<T: Component>(&self) -> Option<Entity> {
        self.storage::<T>()?.first_entity_with()
    }
}
