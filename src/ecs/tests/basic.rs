#[cfg(test)]
pub mod tests {
    use crate::ecs::{Ecs, component::Component, entity::Entity};

    use super::*;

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
        let e = ecs.create_entity();

        ecs.add_component(e, PositionTest(1.0, 2.0, 3.0));

        assert_eq!(
            ecs.get_component::<PositionTest>(e),
            Some(&PositionTest(1.0, 2.0, 3.0))
        );
    }

        #[test]
    fn mutate_component() {
        #[derive(Debug, PartialEq,Clone)]
        struct Velocity(f32, f32, f32);

        let mut ecs = Ecs::new();
        let e = ecs.create_entity();

        ecs.add_component(e, Velocity(1.0, 0.0, 0.0));
        {
            let vel = ecs.get_component_mut::<Velocity>(e).unwrap();
            vel.0 += 10.0;
        }

        assert_eq!(ecs.get_component::<Velocity>(e).unwrap().0, 11.0);
    }

        #[test]
    fn remove_component() {
        #[derive(Debug, PartialEq, Clone)]
        struct Health(i32);

        let mut ecs = Ecs::new();
        let a = ecs.create_entity();
        let b = ecs.create_entity();

        ecs.add_component(a, Health(50));
        ecs.add_component(b, Health(80));

        ecs.remove_component::<Health>(a);

        assert_eq!(ecs.get_component::<Health>(a), None);
        assert_eq!(ecs.get_component::<Health>(b), Some(&Health(80)));
    }

    #[test]
    fn storage_expands_correctly() {
        #[derive(Debug, PartialEq, Clone)]
        struct Flag(bool);

        let mut ecs = Ecs::new();

        let last = ecs.create_entity();
        for _ in 0..500 {
            ecs.create_entity();
        }

        ecs.add_component(last, Flag(true));

        assert_eq!(ecs.get_component::<Flag>(last), Some(&Flag(true)));
    }

    #[test]
    fn resources_store_and_retrieve() {
        #[derive(Debug, PartialEq)]
        struct GlobalScore(i32);

        let mut ecs = Ecs::new();
        ecs.insert_resource(GlobalScore(42));

        assert_eq!(ecs.get_resource::<GlobalScore>(), Some(&GlobalScore(42)));
    }

    #[test]
    fn first_entity_with_component() {
        #[derive(Debug, Clone)]
        struct Marker;

        let mut ecs = Ecs::new();
        let a = ecs.create_entity();
        let _b = ecs.create_entity();
        let c = ecs.create_entity();

        ecs.add_component(c, Marker);

        assert_eq!(ecs.first_entity_with::<Marker>(), Some(c));
    }

       #[test]
    fn split_borrow_res_and_mut_components() {
        #[derive(Debug, Clone)]
        struct Pos(f32);

        #[derive(Debug)]
        struct Input(i32); // pretend it's InputState
        let mut ecs = Ecs::new();

        let e = ecs.create_entity();
        ecs.add_component(e, Pos(1.0));
        ecs.insert_resource(Input(5));

        // Split borrow
        let (resources, components) = ecs.split();

        let input = resources.get::<Input>().unwrap();
        assert_eq!(input.0, 5);

        let pos = components.get_component_mut::<Pos>(e).unwrap();
        pos.0 += input.0 as f32;

        assert_eq!(pos.0, 6.0);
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
    let e = ecs.create_entity();

    ecs.add_component(e, Pos(0.0));
    ecs.add_component(e, Vel(3.0));
    ecs.insert_resource(Time(2.0));

    // --- System ---
    {
        let (resources, components) = ecs.split();

        let dt = resources.get::<Time>().unwrap().0;

        // First gather all the immutable reads:
        let vel_value = components.get_component::<Vel>(e).unwrap().0;

        // Now request your mutable borrow:
        let pos = components.get_component_mut::<Pos>(e).unwrap();

        pos.0 += vel_value * dt;
    }

    assert_eq!(ecs.get_component::<Pos>(e).unwrap().0, 6.0);
}

    #[test]
    fn borrow_two_diff_components() {
        #[derive(Debug, Clone)]
        struct A(i32);

        #[derive(Debug, Clone)]
        struct B(i32);

        let mut ecs = Ecs::new();
        let e = ecs.create_entity();

        ecs.add_component(e, A(10));
        ecs.add_component(e, B(20));

        // should borrow fine
        let x = ecs.get_component::<A>(e).unwrap().0;
        let y = ecs.get_component_mut::<B>(e).unwrap().0;

        assert_eq!(x, 10);
        assert_eq!(y, 20);
    }

}
