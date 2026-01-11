
pub trait InputHandler {
    fn handle_mouse_key(
        &mut self,
        button: winit::event::MouseButton,
        key_state: winit::event::ElementState
    );
    fn handle_key(&mut self, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool;
    fn handle_mouse_movement(&mut self, mouse_dx: f64, mouse_dy: f64);
    fn handle_scroll_delta(&mut self, scroll_dx: f32);
}

pub trait WorldInputHandler<T> {
    fn handle_mouse_key(
        &mut self,
        world: &mut T,
        button: winit::event::MouseButton,
        key_state: winit::event::ElementState
    );
    fn handle_key(&mut self, world: &mut T, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool;
    fn handle_mouse_movement(&mut self,world: &mut T,  mouse_dx: f64, mouse_dy: f64);
}
