use std::time::Duration;

use cgmath::{Point3, Vector3};
use glam::Vec3;

use crate::{ World, camera::{ self, FpsCamera, FpsCameraController }, chunk::Side, chunk_manager::ChunkManager };

pub struct Player {
    pub camera: FpsCamera,
    pub controller: FpsCameraController,
    pub reach_distance: f32,
}

impl Player {
    pub fn new(camera: FpsCamera, controller: FpsCameraController) -> Self {
        Self {
            camera,
            controller,
            reach_distance: 5.0
        }
    }

    /*pub fn get_forward_vector(&self) -> Vec3 {
        let (yaw, pitch) = (self.rotation.x, self.rotation.y);
        Vec3::new(
            pitch.cos() * yaw.sin(),
            -pitch.sin(),
            pitch.cos() * yaw.cos(),
        ).normalize()
    }*/

    pub fn update(&mut self, dt: Duration) {
        self.controller.update_camera(&mut self.camera, dt);
    }

    pub fn left_clicked(&mut self, world: &mut World,) {
        if let Some(hit) = self.raycast(&world.chunk_manager) {
            let pos = (hit.0[0] as i32, hit.0[1] as i32,hit.0[1] as i32);
           world.remove_block(pos);
        }
    }
    pub fn right_clicked(&mut self, world: &mut World,) {
        if let Some(hit) = self.raycast(&world.chunk_manager) {
            let pos = (hit.0[0] as i32, hit.0[1] as i32,hit.0[1] as i32);

           world.place_block(pos, crate::block::Block::Opaque(3));
        }
    }

    pub fn raycast(&self, chunk_manager: &ChunkManager) -> Option<(Vec3, Side)> {
        let origin_ref = self.camera.position;
        let origin = Vec3::new(origin_ref.x, origin_ref.y,origin_ref.z);

        let direction = self.camera.forward(); // we’ll add this to FpsCamera
        let pos_ref = origin;//origin.floor().as_ivec3();
        let mut pos = Vec3::new(pos_ref.x, pos_ref.y,pos_ref.z);

        let step = direction.signum();
        let t_delta = (step / direction).abs();
        let mut t_max = ((pos + step.max(Vec3::ZERO) - origin) / direction).abs();
        //let mut t_max = ((pos.as_vec3() + step.max(<Vector3::<f32>::zero()) - origin) / direction).abs();

        for _ in 0..100 {
            // max distance / step limit
            if let Some(block) = chunk_manager.get_block_global(pos.x as i32, pos.y as i32, pos.z as i32) {
                if block.is_solid() {
                    return Some((pos, Side::from_direction(-step)));
                }
            }

            // Step through voxel grid
            if t_max.x < t_max.y && t_max.x < t_max.z {
                pos.x += step.x;
                t_max.x += t_delta.x;
            } else if t_max.y < t_max.z {
                pos.y += step.y ;
                t_max.y += t_delta.y;
            } else {
                pos.z += step.z;
                t_max.z += t_delta.z;
            }
        }

        None
    }
}

impl input_handler for Player {
    fn handle_mouse_key(&mut self,world: &mut World, button: winit::event::MouseButton, key_state: winit::event::ElementState) {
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

    fn handle_key(&mut self, world: &mut World, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool {
        self.controller.handle_key(key, is_pressed)
    }

    fn handle_mouse_movement(&mut self, world: &mut World, mouse_dx: f64, mouse_dy: f64) {
        self.controller.handle_mouse_movement(mouse_dx, mouse_dy);
    }
}

pub trait input_handler {
    fn handle_mouse_key(&mut self, world: &mut World, button: winit::event::MouseButton, key_state: winit::event::ElementState);
    fn handle_key(&mut self, world: &mut World,key: winit::keyboard::KeyCode, is_pressed: bool) -> bool;
    fn handle_mouse_movement(&mut self, world: &mut World, mouse_dx: f64, mouse_dy: f64);
}
