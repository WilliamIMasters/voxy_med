#[cfg(test)]
mod tests {
    use crate::ecs::Ecs;

    use super::*;
    use std::any::type_name;

    fn log<T: std::fmt::Debug>(label: &str, value: &T) {
        println!("[LOG] {} = {:?}", label, value);
    }

    #[derive(Debug, Clone, PartialEq)]
    struct Position {
        x: f32,
        y: f32,
        z: f32,
    }

    #[test]
    fn create_entities() {
        let mut Ecs = Ecs::new();

        let e1 = Ecs.create_entity();
        log("Created entity e1", &e1);

        let e2 = Ecs.create_entity();
        log("Created entity e2", &e2);

        assert_ne!(e1, e2, "Entities should be unique but were equal!");
    }

    #[test]
    fn add_and_get_component() {
        let mut Ecs = Ecs::new();
        let entity = Ecs.create_entity();

        log("Entity", &entity);

        let pos = Position { x: 1.0, y: 2.0, z: 3.0 };
        log("Position to insert", &pos);

        Ecs.add_component(entity, pos.clone());

        // Inspect Ecs state
        let type_id = std::any::TypeId::of::<Position>();
        let type_name = type_name::<Position>();
        log("Position TypeId", &type_id);

        let contains_type = Ecs.storages.contains_key(&type_id);
        log("Ecs has Position storage?", &contains_type);

        /*if contains_type {
            let storage = Ecs.storages.get(&type_id).unwrap();
            let contains_entity = storage.contains_key(&entity.0);
            log("Position storage contains entity?", &contains_entity);
        }*/

        let fetched = Ecs.get_component::<Position>(entity);
        log("Fetched component", &fetched);

        assert!(
            fetched.is_some(),
            "Failed to fetch component {} for entity {:?}",
            type_name,
            entity
        );

        assert_eq!(
            fetched.unwrap(),
            &pos,
            "Component data mismatch: expected {:?}, got {:?}",
            pos,
            fetched
        );
    }

    #[test]
    fn remove_component() {
        let mut ecs = Ecs::new();
        let entity = ecs.create_entity();
        let pos = Position { x: 10.0, y: 20.0, z: 30.0 };

        ecs.add_component(entity, pos.clone());
        log("Added Position", &pos);

        ecs.remove_component::<Position>(entity);
        log("Removed Position", &entity);

        let fetched = ecs.get_component::<Position>(entity);
        log("Fetched after remove", &fetched);

        assert!(
            fetched.is_none(),
            "Component was removed but still can be fetched."
        );
    }

    #[test]
    fn multiple_components() {
        #[derive(Debug, Clone, PartialEq)]
        struct Velocity(f32, f32, f32);

        let mut Ecs = Ecs::new();
        let entity = Ecs.create_entity();

        let pos = Position { x: 5.0, y: 6.0, z: 7.0 };
        let vel = Velocity(1.0, 2.0, 3.0);

        Ecs.add_component(entity, pos.clone());
        Ecs.add_component(entity, vel.clone());

        log("Added Position", &pos);
        log("Added Velocity", &vel);

        let fetched_pos = Ecs.get_component::<Position>(entity);
        let fetched_vel = Ecs.get_component::<Velocity>(entity);

        log("Fetched Position", &fetched_pos);
        log("Fetched Velocity", &fetched_vel);

        assert!(fetched_pos.is_some(), "Failed to fetch Position");
        assert!(fetched_vel.is_some(), "Failed to fetch Velocity");

        assert_eq!(fetched_pos.unwrap(), &pos);
        assert_eq!(fetched_vel.unwrap(), &vel);
    }
}
