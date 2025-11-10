use std::time::Duration;

use cgmath::{ Point3, Vector3 };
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
            reach_distance: 5.0,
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
        //println!("Camera pitch: {:?}, yaw: {:?}. Camera forward: {:?}. ", self.camera.pitch, self.camera.yaw, self.camera.forward());
        self.controller.update_camera(&mut self.camera, dt);
    }

    pub fn left_clicked(&mut self, world: &mut World) {
        /*if let Some(hit) = self.raycast(&world.chunk_manager) {
            let pos = (hit.0[0] as i32, hit.0[1] as i32, hit.0[1] as i32);
            world.remove_block(pos);
        }*/
        if
            let Some((hit_pos, side)) = Self::raycast(
                self.camera.position,
                self.camera.forward(),
                100.0, // max reach distance
                |block_pos|
                    world.chunk_manager
                        .get_block_global(block_pos.x as i32, block_pos.y as i32, block_pos.z as i32)
                        .map_or(false, |b| b.is_solid())
            )
        {
            world.place_block((hit_pos.x as i32,hit_pos.y as i32,hit_pos.z as i32), crate::block::Block::Empty);
            //println!("Hit block at {:?} on {:?}", hit_pos, side);
        }
    }
    pub fn right_clicked(&mut self, world: &mut World) {
        /*if let Some(hit) = self.raycast(&world.chunk_manager) {
            let pos = (hit.0[0] as i32, hit.0[1] as i32, hit.0[1] as i32);

            world.place_block(pos, crate::block::Block::Opaque(3));
        }*/
        if
            let Some((hit_pos, side)) = Self::raycast(
                self.camera.position,
                self.camera.forward(),
                100.0, // max reach distance
                |block_pos|
                    world.chunk_manager
                        .get_block_global(block_pos.x as i32, block_pos.y as i32, block_pos.z as i32)
                        .map_or(false, |b| b.is_solid())
            )
        {
            let target_pos = hit_pos-side.to_vec3();
            world.place_block((target_pos.x as i32,target_pos.y as i32,target_pos.z as i32), crate::block::Block::Opaque(3));
            println!("Hit block at {:?} on {:?} {:?}", hit_pos, side.axis, side.positive);
        }
    }

    pub fn raycast(
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
        get_block: impl Fn(Vec3) -> bool // callback: true if block is solid
    ) -> Option<(Vec3, Side)> {
        // Normalize direction
        let dir = direction.normalize();
        let mut pos = origin.floor();

        // Step direction (±1 along each axis)
        let step = dir.signum();

        // Compute initial distances to the first voxel boundary
        let next_boundary = pos + step.max(Vec3::ZERO);
        let mut t_max = (next_boundary - origin) / dir;
        t_max = t_max.abs();

        // Distance between crossings (tDelta)
        let t_delta = (step / dir).abs();

        // Total distance travelled
        let mut distance = 0.0;

        while distance < max_distance {
            // Check if we hit a solid block
            if get_block(pos) {
                let hit_normal = -step; // direction from block to ray origin
                return Some((pos, Side::from_direction(hit_normal)));
            }

            // Step to next voxel
            if t_max.x < t_max.y {
                if t_max.x < t_max.z {
                    pos.x += step.x;
                    distance = t_max.x;
                    t_max.x += t_delta.x;
                } else {
                    pos.z += step.z;
                    distance = t_max.z;
                    t_max.z += t_delta.z;
                }
            } else {
                if t_max.y < t_max.z {
                    pos.y += step.y;
                    distance = t_max.y;
                    t_max.y += t_delta.y;
                } else {
                    pos.z += step.z;
                    distance = t_max.z;
                    t_max.z += t_delta.z;
                }
            }
        }

        None
    }

    /*pub fn raycast(&self, chunk_manager: &ChunkManager) -> Option<(Vec3, Side)> {
        println!("pos: {:?}", self.camera.position);
        println!("yaw: {:?}", self.camera.yaw);
        println!("pitch: {:?}", self.camera.pitch);
        println!("forward: {:?}", self.camera.forward());
        
        let origin = self.camera.position - Vec3::splat(0.5) + (self.camera.forward().normalize() * 0.001); // avoid self-hit

        let direction = self.camera.forward().normalize();

        let mut pos = origin.floor();
        println!("PosFloorder: {:?}", pos);
        let step = direction.signum();
        let t_delta = Vec3::new(
            if direction.x != 0.0 {
                (1.0 / direction.x).abs()
            } else {
                f32::INFINITY
            },
            if direction.y != 0.0 {
                (1.0 / direction.y).abs()
            } else {
                f32::INFINITY
            },
            if direction.z != 0.0 {
                (1.0 / direction.z).abs()
            } else {
                f32::INFINITY
            }
        );

        let next_boundary = pos + step.max(Vec3::ZERO);
        let mut t_max = ((next_boundary - origin) / direction).abs();

        for _ in 0..256 {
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
                pos.y += step.y;
                t_max.y += t_delta.y;
            } else {
                pos.z += step.z;
                t_max.z += t_delta.z;
            }
        }

        None
    }*/
}

impl input_handler for Player {
    fn handle_mouse_key(
        &mut self,
        world: &mut World,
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

    fn handle_key(&mut self, world: &mut World, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool {
        self.controller.handle_key(key, is_pressed)
    }

    fn handle_mouse_movement(&mut self, world: &mut World, mouse_dx: f64, mouse_dy: f64) {
        self.controller.handle_mouse_movement(mouse_dx, mouse_dy);
    }
}

pub trait input_handler {
    fn handle_mouse_key(
        &mut self,
        world: &mut World,
        button: winit::event::MouseButton,
        key_state: winit::event::ElementState
    );
    fn handle_key(&mut self, world: &mut World, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool;
    fn handle_mouse_movement(&mut self, world: &mut World, mouse_dx: f64, mouse_dy: f64);
}
