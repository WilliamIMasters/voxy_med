use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(pub u32);

#[allow(dead_code)]
pub struct EntityManager {
    next_id: u32,
    dead_entities: HashSet<Entity>,
}
#[allow(dead_code)]
impl EntityManager {
    pub fn new() -> Self {
        EntityManager { next_id: 0, dead_entities: HashSet::new() }
    }

    pub fn spawn(&mut self) -> Entity {
        let entity = Entity(self.next_id);
        self.next_id += 1;
        entity
    }

    pub fn despawn(&mut self, entity: Entity) {
        if self.is_alive(entity) {
            self.dead_entities.insert(entity);
        }
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        if entity.0 >= self.next_id {
            //panic!("Entity ID {} is out of bounds", entity.0);
        }
        !self.dead_entities.contains(&entity)
    }
}