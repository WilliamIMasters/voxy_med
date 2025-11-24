use cgmath::num_traits::clamp;
use glam::IVec3;

use crate::{
    block::Block,
    chunk_manager::{ChunkManager, LocalBlockPos},
    engine::{
        input::{InputHandler, WorldInputHandler},
        update::Updateable,
    },
    player::{self, Player},
};

const PLAYER_CHUNK_LOAD_RADIUS: i32 = 8;
pub struct World {
    pub player: Player,

    pub chunk_manager: ChunkManager,
}

impl World {
    pub fn place_block(&mut self, pos: (i32, i32, i32), block: Block) {
        let (x, y, z) = pos;
        self.chunk_manager.set_block_global(x, y, z, block);
    }

    pub fn remove_block(&mut self, pos: (i32, i32, i32)) {
        let (x, y, z) = pos;
        self.chunk_manager.set_block_global(x, y, z, Block::Empty);
    }

    fn required_chunks_around_pos(&mut self, pos: IVec3, radius: i32) -> Vec<IVec3> {
        let min_y = -8;
        let max_y = 8;

        let mut needed = Vec::new();

        for x in -radius..=radius {
            for y in min_y..=max_y {
                for z in -radius..=radius {
                    let chunk_pos = IVec3::new(pos.x + x, y, pos.z + z);
                    //self.chunk_manager.load_chunk_if_not_loaded(chunk_pos);
                    needed.push(chunk_pos);
                }
            }
        }
        needed
    }

    pub fn update_loaded_chunks(&mut self, required_chunks: Vec<IVec3>) {
        for chunk_pos in required_chunks {
            self.chunk_manager.load_chunk_if_not_loaded(&chunk_pos);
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
}

impl InputHandler for World {
    fn handle_mouse_key(
        &mut self,
        button: winit::event::MouseButton,
        key_state: winit::event::ElementState,
    ) {
        self.player
            .handle_mouse_key(&mut self.chunk_manager, button, key_state);
    }

    fn handle_key(&mut self, key: winit::keyboard::KeyCode, is_pressed: bool) -> bool {
        self.player
            .handle_key(&mut self.chunk_manager, key, is_pressed)
    }

    fn handle_mouse_movement(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.player
            .handle_mouse_movement(&mut self.chunk_manager, mouse_dx, mouse_dy)
    }
}

impl Updateable for World {
    fn update(&mut self, dt: std::time::Duration) {
        self.player.update(dt);

        let player_global_pos = self.player.camera.position;
        let play_chunk_position = LocalBlockPos::from_global_vec3(player_global_pos).chunk_pos;
        //   println!("Player chunk position: {:?}", play_chunk_position);


        let required_chunks = self.required_chunks_around_pos(play_chunk_position, PLAYER_CHUNK_LOAD_RADIUS);

        self.update_loaded_chunks(required_chunks);

    }
}
