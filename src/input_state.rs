use std::collections::HashSet;

use winit::{event::MouseButton, keyboard::KeyCode};

pub struct InputState {
    pub keys_down: HashSet<KeyCode>,
    pub mouse_buttons_down: HashSet<MouseButton>,
    pub mouse_delta: (f64, f64),
    pub mouse_scroll: f32,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            keys_down: HashSet::new(),
            mouse_buttons_down: HashSet::new(),
            mouse_delta: (0.0, 0.0),
            mouse_scroll: 0.0,
        }
    }

    pub fn is_down(&self, key: KeyCode) -> bool {
        self.keys_down.contains(&key)
    }

    pub fn is_mouse_down(&self, b: MouseButton) -> bool {
        self.mouse_buttons_down.contains(&b)
    }

    pub fn handle_key(&mut self, button: KeyCode, is_pressed: bool) {
        //print!("Handling key: {:?} pressed: {}\n", button, is_pressed);
        match is_pressed {
            true => {
                self.keys_down.insert(button);
            }
            false => {
                self.keys_down.remove(&button);
            }
        }
    }

    pub fn handle_mouse_key(&mut self, button: MouseButton, key_state: winit::event::ElementState) {
        match key_state {
            winit::event::ElementState::Pressed => {
                self.mouse_buttons_down.insert(button);
            }
            winit::event::ElementState::Released => {
                self.mouse_buttons_down.remove(&button);
            }
        }
    }
}