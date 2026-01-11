use std::time::Duration;

use glam::{ IVec3, Vec3 };

use crate::{
    camera::{ FpsCamera, FpsCameraController },
    chunk::{ Axis, Side },
    chunk_manager::ChunkManager,
    engine::{ input:: WorldInputHandler , update::Updateable },
};

#[deprecated]
pub struct Player {
    pub camera: FpsCamera,
    pub controller: FpsCameraController,
    pub reach_distance: u8,
}

impl Player {
    pub fn new(camera: FpsCamera, controller: FpsCameraController) -> Self {
        Self {
            camera,
            controller,
            reach_distance: 8,
        }
    }

    pub fn left_clicked(&mut self, chunk_manager: &mut ChunkManager) {
        if let Some((hit_pos, _side)) = self.raycast(&chunk_manager) {
            chunk_manager.set_block_global(hit_pos.x, hit_pos.y, hit_pos.z, crate::block::Block::Empty);
        }
    }
    pub fn right_clicked(&mut self, chunk_manager: &mut ChunkManager) {
        if let Some((hit_pos, side)) = self.raycast(&chunk_manager) {
            let place_pos = hit_pos + side.to_vec3();
            chunk_manager.set_block_global(place_pos.x, place_pos.y, place_pos.z, crate::block::Block::lead_glass());
        }
    }

    pub fn raycast(&self, chunk_manager: &ChunkManager) -> Option<(IVec3, Side)> {
        let origin = self.camera.position;
        let dir = self.camera.forward().normalize();

        // Start voxel and DDA setup
        let mut pos = origin.floor().as_ivec3();
        let step = dir.signum();
        let t_delta = (step / dir).abs();
        let mut t_max = ((pos.as_vec3() + step.max(Vec3::ZERO) - origin) / dir).abs();

        let mut last_side = Side { axis: Axis::X, positive: true }; // placeholder

        for _ in 0..(self.reach_distance+1) {
            // Check the current voxel
            if let Some(block) = chunk_manager.get_block_global(pos.x, pos.y, pos.z) {
                if block.is_solid() {
                    return Some((pos, last_side));
                }
            }

            // Step through voxel grid
            if t_max.x < t_max.y && t_max.x < t_max.z {
                pos.x += step.x as i32;
                last_side = Side { axis: Axis::X, positive: step.x < 0.0 };
                t_max.x += t_delta.x;
            } else if t_max.y < t_max.z {
                pos.y += step.y as i32;
                last_side = Side { axis: Axis::Y, positive: step.y < 0.0 };
                t_max.y += t_delta.y;
            } else {
                pos.z += step.z as i32;
                last_side = Side { axis: Axis::Z, positive: step.z < 0.0 };
                t_max.z += t_delta.z;
            }
        }

        None
    }

}

impl Updateable for Player {
    fn update(&mut self, dt: Duration) {
        self.controller.update_camera(&mut self.camera, dt);
    }
}

impl WorldInputHandler<ChunkManager> for Player {
    fn handle_mouse_key(
        &mut self,
        world: &mut ChunkManager,
        button: winit::event::MouseButton,
        key_state: winit::event::ElementState
    ) {
        if !key_state.is_pressed() {
            return;
        }
        match button {
            winit::event::MouseButton::Left => {
                self.left_clicked(world);
            }
            winit::event::MouseButton::Right => {
                self.right_clicked(world);
            }

            _ => {}
        }
    }

    fn handle_key(&mut self, _world: &mut ChunkManager, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool {
        self.controller.handle_key(key, is_pressed)
    }

    fn handle_mouse_movement(&mut self, _world: &mut ChunkManager, mouse_dx: f64, mouse_dy: f64) {
        self.controller.handle_mouse_movement(mouse_dx, mouse_dy);
    }
}
