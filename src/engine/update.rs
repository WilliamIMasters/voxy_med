use std::time::Duration;


pub trait Updateable {
    fn update(&mut self, dt: Duration);
}