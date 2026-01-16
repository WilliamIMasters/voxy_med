use cgmath::Rad;
use glam::Vec3;
use winit::keyboard::KeyCode;

use crate::{
    camera::FpsCamera,
    chunk_manager::{ ChunkManager, LocalBlockPos },
    ecs::{ Ecs, basic_components::{ PlayerTag, Transform, Velocity } },
    input_state::InputState,
    raycast::raycast,
    world::DebugInv,
};

pub fn load_chunks_around_player_system(ecs: &mut Ecs, _dt: f32, chunk_manager: &mut ChunkManager, player_chunk_load_radius: i32) {
    let player_global_pos = ecs
        .first_entity_with::<PlayerTag>()
        .and_then(|player_entity| { ecs.get_component::<Transform>(player_entity).map(|transform| transform.position) })
        .unwrap_or(glam::Vec3::ZERO);

    let player_chunk_position = LocalBlockPos::from_global_vec3(player_global_pos).chunk_pos;
    let player_column_position = glam::IVec2::new(player_chunk_position.x, player_chunk_position.z);

    let required_columns = ChunkManager::required_chunk_columns_around_pos(
        player_column_position,
        player_chunk_load_radius
    );

    for column_pos in required_columns {
        chunk_manager.load_column_if_not_loaded(&column_pos);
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
    let player_index = match ecs.first_entity_with::<PlayerTag>() {
        Some(p) => p.0 as usize,
        None => {
            return;
        }
    };

    let (resources, components) = ecs.split();

    let input = resources.get::<InputState>().unwrap();

    let just_left_clicked = input.is_mouse_just_down(winit::event::MouseButton::Left);
    let just_right_clicked = input.is_mouse_just_down(winit::event::MouseButton::Right);

    if !just_left_clicked && !just_right_clicked {
        return;
    }

    let transform_storage = components.storage::<Transform>().unwrap();
    let fps_cam_storage = components.storage::<FpsCamera>().unwrap();
    let debug_inv_storage = components.storage::<DebugInv>().unwrap();

    let transforms = transform_storage.data.borrow();
    let fps_cams = fps_cam_storage.data.borrow();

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
        if
            let Some((hit_pos, side)) = raycast(transform.position, fps_cam.forward(), 8, |pos| {
                chunk_manager.get_block_global(pos.x, pos.y, pos.z)
            })
        {
            let debug_invs = &debug_inv_storage.data.borrow();
            // gets selected block in hotbar
            let debug_inv = match &debug_invs[player_index] {
                Some(b) => b,
                None => {
                    return;
                }
            };
            let block = match debug_inv.get_selected_block() {
                Some(b) => b,
                None => {
                    return;
                }
            };

            let place_pos = hit_pos + side.to_vec3();
            chunk_manager.set_block_global(place_pos.x, place_pos.y, place_pos.z, block);
        }
    }
}

pub fn hot_bar_input_system(ecs: &mut Ecs, _dt: f32) {
    let player_index = match ecs.first_entity_with::<PlayerTag>() {
        Some(p) => p.0 as usize,
        None => {
            return;
        }
    };

    let (resources, components) = ecs.split();

    let input = resources.get::<InputState>().unwrap();

    let inv_storage = components.storage::<DebugInv>().unwrap();

    let mut invs = inv_storage.data.borrow_mut();

    let player_inv = match &mut invs[player_index] {
        Some(p) => p,
        None => {
            return;
        }
    };

    if input.is_just_down(KeyCode::Digit1) {
        player_inv.selected_index = 0;
    } else if input.is_just_down(KeyCode::Digit2) {
        player_inv.selected_index = 1;
    } else if input.is_just_down(KeyCode::Digit3) {
        player_inv.selected_index = 2;
    } else if input.is_just_down(KeyCode::Digit4) {
        player_inv.selected_index = 3;
    } else if input.is_just_down(KeyCode::Digit5) {
        player_inv.selected_index = 4;
    } else if input.is_just_down(KeyCode::Digit6) {
        player_inv.selected_index = 5;
    } else if input.is_just_down(KeyCode::Digit7) {
        player_inv.selected_index = 6;
    } else if input.is_just_down(KeyCode::Digit8) {
        player_inv.selected_index = 7;
    } else if input.is_just_down(KeyCode::Digit9) {
        player_inv.selected_index = 8;
    } else if input.is_just_down(KeyCode::Digit0) {
        player_inv.selected_index = 9;
    }

    if input.mouse_scroll == 0.0 {
        return;
    }

    if input.mouse_scroll > 0.0 {
        previous_slot(player_inv);
    } else {
        next_slot(player_inv);
    }
    println!("{}", player_inv.selected_index);
}

fn previous_slot(inv: &mut DebugInv) {
    if inv.selected_index == 0 {
        inv.selected_index = 9;
    } else {
        inv.selected_index -= 1;
    }
}

fn next_slot(inv: &mut DebugInv) {
    if inv.selected_index >= 9 {
        inv.selected_index = 0;
    } else {
        inv.selected_index += 1;
    }
}
