use cgmath::{ Rad, num_traits::clamp };
use glam::{ IVec3, Vec3 };
use winit::keyboard::KeyCode;

use crate::{
    block::Block,
    camera::FpsCamera,
    chunk_manager::{ ChunkManager, LocalBlockPos },
    ecs::{ Ecs, basic_components::{ PlayerTag, Transform, Velocity } },
    engine::{ input::{ InputHandler, WorldInputHandler }, update::Updateable },
    fps,
    input_state::InputState,
    player::{ self, Player },
    raycast::raycast,
};

const PLAYER_CHUNK_LOAD_RADIUS: i32 = 8;
pub struct World {
    // pub player: Player,
    pub ecs: Ecs,

    pub chunk_manager: ChunkManager,
}

impl InputHandler for World {
    fn handle_mouse_key(&mut self, button: winit::event::MouseButton, key_state: winit::event::ElementState) {
        self.ecs.resources.get_mut::<InputState>().unwrap().handle_mouse_key(button, key_state);
        //self.player.handle_mouse_key(&mut self.chunk_manager, button, key_state);
    }

    fn handle_key(&mut self, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool {
        self.ecs.resources.get_mut::<InputState>().unwrap().handle_key(key, is_pressed);
        //self.player.handle_key(&mut self.chunk_manager, key, is_pressed)

        true
    }

    fn handle_mouse_movement(&mut self, mouse_dx: f64, mouse_dy: f64) {
        //self.player.handle_mouse_movement(&mut self.chunk_manager, mouse_dx, mouse_dy)
        let input_state = self.ecs.resources.get_mut::<InputState>().unwrap();
        input_state.mouse_delta.0 += mouse_dx;
        input_state.mouse_delta.1 += mouse_dy;
        // self.ecs.resources.get_mut::<InputState>().unwrap().mouse_delta = (mouse_dx, mouse_dy);
    }
}

impl Updateable for World {
    fn update(&mut self, dt: std::time::Duration) {
        // self.player.update(dt);

        fps_controller_system(&mut self.ecs, dt.as_secs_f32());
        load_chunks_around_player_system(&mut self.ecs, dt.as_secs_f32(), &mut self.chunk_manager);
        fps_interaction_system(&mut self.ecs, dt.as_secs_f32(), &mut self.chunk_manager);

        self.ecs.resources.get_mut::<InputState>().unwrap().after_update();
    }
}

pub fn load_chunks_around_player_system(ecs: &mut Ecs, _dt: f32, chunk_manager: &mut ChunkManager) {
    let player_global_pos = ecs
        .first_entity_with::<PlayerTag>()
        .and_then(|player_entity| { ecs.get_component::<Transform>(player_entity).map(|transform| transform.position) })
        .unwrap_or(glam::Vec3::ZERO);

    let play_chunk_position = LocalBlockPos::from_global_vec3(player_global_pos).chunk_pos;

    let required_chunks = ChunkManager::required_chunks_around_pos(play_chunk_position, PLAYER_CHUNK_LOAD_RADIUS);

    for chunk_pos in required_chunks {
        chunk_manager.load_chunk_if_not_loaded(&chunk_pos);
    }

    /*let existing = self.chunk_manager.get_chunk_statuses();

        for pos in existing {
            let chunk_pos = IVec3::new(pos.0.0, pos.0.1, pos.0.2);
            if required_chunks.contains(&chunk_pos) {
                continue;
            }

            //clear mesh
            self.chunk_manager.unload_chunk((chunk_pos.x));
        }*/
}

pub fn fps_controller_system(ecs: &mut Ecs, dt: f32) {
    //
    // 1. Split ECS
    //
    let (resources, components) = ecs.split();

    //
    // 2. Read input
    //
    let input = resources.get::<InputState>().unwrap();
    let (mouse_dx, mouse_dy) = input.mouse_delta;

    //
    // 3. Borrow storages immutably
    //
    let transform_storage = components.storage::<Transform>().unwrap();
    let fps_cam_storage = components.storage::<FpsCamera>().unwrap();
    let velocity_storage = components.storage::<Velocity>().unwrap();
    let tag_storage = components.storage::<PlayerTag>().unwrap();

    //
    // 4. Borrow contents mutably/immutably through interior mutability
    //
    let mut transforms = transform_storage.data.borrow_mut();
    let mut fps_cams = fps_cam_storage.data.borrow_mut();
    let mut velocities = velocity_storage.data.borrow_mut();
    let tags = tag_storage.data.borrow(); // immutable

    //
    // 5. Iterate over entities with PlayerTag
    //
    for i in 0..tags.len() {
        if tags[i].is_none() {
            continue;
        }

        let transform = match &mut transforms[i] {
            Some(t) => t,
            None => {
                continue;
            }
        };

        let fps_cam = match &mut fps_cams[i] {
            Some(t) => t,
            None => {
                continue;
            }
        };

        let velocity = match &mut velocities[i] {
            Some(v) => v,
            None => {
                continue;
            }
        };

        // ------------ ROTATION ------------
        let sensitivity = 0.002;
        transform.rotation.x += (mouse_dx as f32) * sensitivity;
        transform.rotation.y -= (mouse_dy as f32) * sensitivity;

        transform.rotation.y = transform.rotation.y.clamp(-1.54, 1.54);

        // ------------ MOVEMENT ------------
        let yaw = transform.rotation.x;
        let (sin_y, cos_y) = yaw.sin_cos();

        let forward = Vec3::new(sin_y, 0.0, -cos_y);
        let right = Vec3::new(cos_y, 0.0, sin_y);

        let mut wish = Vec3::ZERO;

        if input.is_down(KeyCode::KeyW) {
            wish += forward;
        }
        if input.is_down(KeyCode::KeyS) {
            wish -= forward;
        }
        if input.is_down(KeyCode::KeyD) {
            wish += right;
        }
        if input.is_down(KeyCode::KeyA) {
            wish -= right;
        }
        if input.is_down(KeyCode::Space) {
            wish.y += 1.0;
        }
        if input.is_down(KeyCode::ShiftLeft) {
            wish.y -= 1.0;
        }

        if wish.length_squared() > 0.0 {
            wish = wish.normalize();
        }

        let walk_speed = 10.0;
        let sprint_speed = 15.0;

        let speed = if input.is_down(KeyCode::ControlLeft) { sprint_speed } else { walk_speed };

        velocity.value = wish * speed;

        transform.position += velocity.value * dt;
        fps_cam.position = transform.position;

        fps_cam.yaw = Rad(transform.rotation.x);
        fps_cam.pitch = Rad(transform.rotation.y);
    }
}

pub fn fps_interaction_system(ecs: &mut Ecs, _dt: f32, chunk_manager: &mut ChunkManager) {
    let (resources, components) = ecs.split();

    let input = resources.get::<InputState>().unwrap();

    let just_left_clicked = input.is_mouse_just_down(winit::event::MouseButton::Left);
    let just_right_clicked = input.is_mouse_just_down(winit::event::MouseButton::Right);

    if !just_left_clicked && !just_right_clicked {
        return;
    }

    let transform_storage = components.storage::<Transform>().unwrap();
    let fps_cam_storage = components.storage::<FpsCamera>().unwrap();
    let tag_storage = components.storage::<PlayerTag>().unwrap();

    let mut transforms = transform_storage.data.borrow();
    let mut fps_cams = fps_cam_storage.data.borrow();
    let tags = tag_storage.data.borrow();

    let possible_player_index = tags
        .iter()
        .enumerate()
        .find(|(_, tag)| tag.is_some())
        .map(|(i, _)| i);
    let player_index = match possible_player_index {
        Some(pi) => pi,
        None => {
            return;
        }
    };

    let transform = match &transforms[player_index] {
        Some(t) => t,
        None => {
            return;
        }
    };
    let fps_cam = match &fps_cams[player_index] {
        Some(t) => t,
        None => {
            return;
        }
    };

    if just_left_clicked {
        println!("Attempting to break block!");
        if
            let Some((hit_pos, _side)) = raycast(transform.position, fps_cam.forward(), 8, |pos| {
                chunk_manager.get_block_global(pos.x, pos.y, pos.z)
            })
        {
            println!("Raycast hit! {:?}", hit_pos);
            // self.raycast(&chunk_manager) {
            chunk_manager.set_block_global(hit_pos.x, hit_pos.y, hit_pos.z, crate::block::Block::Empty);
        }
    } else if just_right_clicked {
        println!("Attempting to place block!");
        if
            let Some((hit_pos, side)) = raycast(transform.position, fps_cam.forward(), 8, |pos| {
                chunk_manager.get_block_global(pos.x, pos.y, pos.z)
            })
        {
            // self.raycast(&chunk_manager) {
            let place_pos = hit_pos + side.to_vec3();
            chunk_manager.set_block_global(place_pos.x, place_pos.y, place_pos.z, crate::block::Block::birch_log());
        }
    }
}
