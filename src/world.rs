use crate::{
    block::Block,
    camera::{ self },
    chunk_manager::{ ChunkManager },
    custom_systems::{
        fps_controller_system,
        fps_interaction_system,
        hot_bar_input_system,
        load_chunks_around_player_system,
    },
    ecs::{ Ecs, basic_components::{ PlayerTag, Transform, Velocity } },
    engine::{ input::InputHandler, update::Updateable },
    input_state::InputState,
};

struct WorldSettings {
    render_radius: i32,
}

pub struct World {
    // pub player: Player,
    pub ecs: Ecs,
    pub chunk_manager: ChunkManager,
    pub world_settings: WorldSettings
}
#[derive(Clone, Debug)]
pub struct DebugInv {
    pub blocks: [Option<Block>; 10],
    pub selected_index: u8,
}
impl DebugInv {
    pub fn new() -> Self {
        Self {
            blocks: [
                Some(Block::grass()),
                Some(Block::dirt()),
                Some(Block::stone()),
                Some(Block::birch_log()),
                Some(Block::birch_leaves()),
                Some(Block::lead_glass()),
                Some(Block::water()),
                None,
                None,
                None,
            ],
            selected_index: 0,
        }
    }

    pub fn get_selected_block(&self) -> Option<Block> {
        return self.blocks[self.selected_index as usize];
    }
}

impl World {
    pub fn new() -> Self {
        let world_generator = crate::world_generator::WorldGenerator::new(123);
        let chunk_manager = ChunkManager::new(world_generator);

        let mut ecs = Ecs::new();

        let player = ecs.spawn();
        let camera = camera::FpsCamera::new((0.0, 5.0, 10.0), cgmath::Deg(-90.0), cgmath::Deg(-20.0));
        ecs.add_component(player, camera);
        ecs.add_component(player, PlayerTag);
        ecs.add_component(player, Transform::new(0.0, 5.0, 10.0));
        ecs.add_component(player, Velocity::new());
        ecs.add_component(player, DebugInv::new());

        ecs.insert_resource(InputState::new());
        
        let world_settings = WorldSettings{render_radius: 8};

        Self { ecs, chunk_manager, world_settings }
    }

    pub fn set_render_radius(&mut self, radius: i32) {
        self.world_settings.render_radius = radius;
    }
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

    fn handle_scroll_delta(&mut self, scroll_dy: f32) {
        let input_state = self.ecs.resources.get_mut::<InputState>().unwrap();
        input_state.mouse_scroll = scroll_dy;
    }
}

impl Updateable for World {
    fn update(&mut self, dt: std::time::Duration) {
        // self.player.update(dt);

        let dt_secs = dt.as_secs_f32();

        hot_bar_input_system(&mut self.ecs, dt_secs);
        fps_controller_system(&mut self.ecs, dt_secs);
        let load_radius = self.world_settings.render_radius;//self.world_settings.player_chunk_load_radius;
        load_chunks_around_player_system(&mut self.ecs, dt_secs, &mut self.chunk_manager, load_radius);
        fps_interaction_system(&mut self.ecs, dt_secs, &mut self.chunk_manager);

        self.ecs.resources.get_mut::<InputState>().unwrap().after_update();
    }
}
