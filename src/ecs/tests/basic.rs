#[cfg(test)]
mod tests {
    use crate::ecs::{Ecs, entity::Entity};

    #[test]
    fn create_entities() {
        let mut ecs = Ecs::new();

        let a = ecs.spawn();
        let b = ecs.spawn();
        let c = ecs.spawn();

        assert_eq!(a, Entity(0));
        assert_eq!(b, Entity(1));
        assert_eq!(c, Entity(2));
    }

    #[test]
    fn add_and_get_component() {
        #[derive(Debug, PartialEq, Clone)]
        struct PositionTest(f32, f32, f32);

        let mut ecs = Ecs::new();
        let e = ecs.spawn();

        ecs.add_component(e, PositionTest(1.0, 2.0, 3.0));

        let pos_ref = ecs.get_component::<PositionTest>(e).unwrap();
        assert_eq!(*pos_ref, PositionTest(1.0, 2.0, 3.0));
    }

    #[test]
    fn mutate_component() {
        #[derive(Debug, PartialEq, Clone)]
        struct Velocity(f32, f32, f32);

        let mut ecs = Ecs::new();
        let e = ecs.spawn();

        ecs.add_component(e, Velocity(1.0, 0.0, 0.0));

        {
            let mut vel = ecs.get_component_mut::<Velocity>(e).unwrap();
            vel.0 += 10.0;
        }

        let vel = ecs.get_component::<Velocity>(e).unwrap();
        assert_eq!(vel.0, 11.0);
    }

    #[test]
    fn remove_component() {
        #[derive(Debug, PartialEq, Clone)]
        struct Health(i32);

        let mut ecs = Ecs::new();
        let a = ecs.spawn();
        let b = ecs.spawn();

        ecs.add_component(a, Health(50));
        ecs.add_component(b, Health(80));

        ecs.remove_component::<Health>(a);

        assert!(ecs.get_component::<Health>(a).is_none());
        assert_eq!(*ecs.get_component::<Health>(b).unwrap(), Health(80));
    }

    #[test]
    fn storage_expands_correctly() {
        #[derive(Debug, PartialEq, Clone)]
        struct Flag(bool);

        let mut ecs = Ecs::new();

        let last = ecs.spawn();
        for _ in 0..500 {
            ecs.spawn();
        }

        ecs.add_component(last, Flag(true));

        assert_eq!(*ecs.get_component::<Flag>(last).unwrap(), Flag(true));
    }

    #[test]
    fn resources_store_and_retrieve() {
        #[derive(Debug, PartialEq)]
        struct GlobalScore(i32);

        let mut ecs = Ecs::new();
        ecs.insert_resource(GlobalScore(42));

        let res = ecs.get_resource::<GlobalScore>().unwrap();
        assert_eq!(*res, GlobalScore(42));
    }

    #[test]
    fn first_entity_with_component() {
        #[derive(Debug, Clone)]
        struct Marker;

        let mut ecs = Ecs::new();
        let _a = ecs.spawn();
        let _b = ecs.spawn();
        let c = ecs.spawn();

        ecs.add_component(c, Marker);

        assert_eq!(ecs.first_entity_with::<Marker>(), Some(c));
    }

    #[test]
    fn split_borrow_res_and_mut_components() {
        #[derive(Debug, Clone)]
        struct Pos(f32);

        #[derive(Debug)]
        struct Input(i32);

        let mut ecs = Ecs::new();

        let e = ecs.spawn();
        ecs.add_component(e, Pos(1.0));
        ecs.insert_resource(Input(5));

        let (resources, components) = ecs.split();

        let input = resources.get::<Input>().unwrap();
        assert_eq!(input.0, 5);

        {
            let mut pos = components.get_component_mut::<Pos>(e).unwrap();
            pos.0 += input.0 as f32;
        }

        let pos_final = ecs.get_component::<Pos>(e).unwrap();
        assert_eq!(pos_final.0, 6.0);
    }

    #[test]
    fn multi_system_simulation() {
        #[derive(Debug, PartialEq, Clone)]
        struct Pos(f32);

        #[derive(Debug, PartialEq, Clone)]
        struct Vel(f32);

        #[derive(Debug)]
        struct Time(f32);

        let mut ecs = Ecs::new();
        let e = ecs.spawn();

        ecs.add_component(e, Pos(0.0));
        ecs.add_component(e, Vel(3.0));
        ecs.insert_resource(Time(2.0));

        {
            let (resources, components) = ecs.split();

            let dt = resources.get::<Time>().unwrap().0;

            let vel_value = components.get_component::<Vel>(e).unwrap().0;

            let mut pos = components.get_component_mut::<Pos>(e).unwrap();
            pos.0 += vel_value * dt;
        }

        let pos_final = ecs.get_component::<Pos>(e).unwrap();
        assert_eq!(pos_final.0, 6.0);
    }

    #[test]
    fn borrow_two_diff_components() {
        #[derive(Debug, Clone)]
        struct A(i32);

        #[derive(Debug, Clone)]
        struct B(i32);

        let mut ecs = Ecs::new();
        let e = ecs.spawn();

        ecs.add_component(e, A(10));
        ecs.add_component(e, B(20));

        let a = ecs.get_component::<A>(e).unwrap().0;
        let b = ecs.get_component_mut::<B>(e).unwrap();

        assert_eq!(a, 10);
        assert_eq!(b.0, 20);
    }

    #[test]
    fn despawn_entity() {
        #[derive(Debug, PartialEq, Clone)]
        struct TestComp(i32);

        let mut ecs = Ecs::new();
        let e = ecs.spawn();

        ecs.add_component(e, TestComp(100));

        assert!(ecs.entities.is_alive(e));
        ecs.entities.despawn(e);
        assert!(!ecs.entities.is_alive(e));
        //assert!(ecs.get_component::<TestComp>(e).is_none());
    }
}
