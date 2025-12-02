use glam::Vec3;

pub trait Component: 'static + Sized + Clone {}
// impl<T: 'static> Component for T{}
impl<T: 'static + Sized + Clone> Component for T {}

pub trait ComponentStorage {
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

pub struct Storage<T: Component> {
    pub data: Vec<Option<T>>,
}
impl <T:Component> Storage<T> {
    pub fn new() -> Self {
        Storage {
            data: Vec::new(),
        }
    }
}
impl<T: Component> ComponentStorage for Storage<T> {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

