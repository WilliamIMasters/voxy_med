use crate::ecs::Ecs;

pub trait System {
    fn update(&mut self, ecs: &mut Ecs, delta_time: f32);
}