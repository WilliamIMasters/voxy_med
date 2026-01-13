use crossbeam_channel::unbounded;
use glam::{IVec2, IVec3};
use log::{ Log, logger };
use std::fmt::format;
use std::sync::Arc;
use std::time::{ Duration, Instant };
use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ ActiveEventLoop, EventLoop },
    keyboard::{ KeyCode, PhysicalKey },
    window::Window,
};

use crate::camera::FpsCamera;
use crate::chunk_manager::ColumnData;
use crate::ecs::Ecs;
use crate::ecs::basic_components::{ PlayerTag, Transform, Velocity };
use crate::input_state::InputState;
use crate::mesher::{ ColumnMeshJob, MeshJob, column_mesh_worker, mesh_worker };
use crate::ui_state::UiState;
use crate::world::DebugInv;
use crate::{
    camera::Projection,
    chunk_manager::ChunkManager,
    debug_data::{ DebugData, DebugOptions, ToDebugString },
    engine::{ input::{ InputHandler, WorldInputHandler }, update::Updateable },
    player::Player,
    render::RenderState,
    world::World,
    world_generator::WorldGenerator,
};

mod block;
mod camera;
pub mod chunk;
mod chunk_manager;
mod debug_data;
mod ecs;
mod engine;
mod fps;
mod gui;
mod input_state;
mod mesher;
mod player;
mod render;
mod texture;
mod world;
pub mod world_generator;
mod logger;
mod raycast;
mod ui_state;
mod debug;

pub struct State {
    render_state: RenderState,
    window: Arc<Window>,

    projection: Projection,

    ui_state: UiState,
    //debug_options: debug::DebugOptions,

    //mesh_job_sender: crossbeam_channel::Sender<mesher::MeshJob>,
    //mesh_job_receiver: crossbeam_channel::Receiver<mesher::MeshResult>,

    mesh_job_sender: crossbeam_channel::Sender<mesher::ColumnMeshJob>,
    mesh_job_receiver: crossbeam_channel::Receiver<mesher::ColumnMeshResult>,

    world: World,
}

impl State {
    async fn new(window: Arc<Window>) -> anyhow::Result<State> {
        let _ = window.set_cursor_grab(winit::window::CursorGrabMode::Confined);
        window.set_cursor_visible(false);
        let size = window.inner_size();

        let mut world = World::new();

        let projection = camera::Projection::new(size.width, size.height, cgmath::Deg(45.0), 0.1, 1000.0);
        world.ecs.insert_resource(projection);

        let player = world.ecs.first_entity_with::<PlayerTag>().unwrap();

        let player_cam = world.ecs.get_component::<FpsCamera>(player).unwrap().clone();
        let projection_res = world.ecs.resources.get::<Projection>().unwrap();

        let (mesh_job_tx, mesh_job_rx) = unbounded();
        let (mesh_result_tx, mesh_result_rx) = unbounded();

        std::thread::spawn(move || {
            column_mesh_worker(mesh_job_rx, mesh_result_tx);
        });

        let ui_state = UiState::new();

        match RenderState::new(&window, &player_cam, projection_res).await {
            Ok(render_state) =>
                Ok(Self {
                    render_state,
                    window,
                    projection: projection_res.clone(),

                    ui_state,
                    //debug_options: DebugOptions::default(),
                    world,
                    mesh_job_sender: mesh_job_tx,
                    mesh_job_receiver: mesh_result_rx,
                }),
            Err(_) => todo!(),
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.projection.resize(width, height);

            self.render_state.config.width = width;
            self.render_state.config.height = height;
            self.render_state.surface.configure(&self.render_state.device, &self.render_state.config);
            self.render_state.is_surface_configured = true;
            self.render_state.depth_texture = texture::Texture::create_depth_texture(
                &self.render_state.device,
                &self.render_state.config,
                "depth_texture"
            );
        }
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        //time_scope!("frame total");
        {
            //time_scope!("take dirty + send");
            let dirty = self.world.chunk_manager.take_dirty_columns(8);

            for col in dirty {
                let Some(column) = self.world.chunk_manager.get_column(col) else {
                    continue;
                };
                let neighbours = self.world.chunk_manager.collect_neighbour_columns(col);

                if
                    let Err(err) = self.mesh_job_sender.send(ColumnMeshJob {
                        column_pos: IVec2::new(col.0, col.1),
                        column_data: ColumnData::from_column(Some(column)).unwrap(),
                        neighbours: neighbours,
                    })
                {
                    logger::log(format!("Mesh worker channel closed: {:?}", err));
                }
            }
        }

        // let mut world_updated = false;
        // while let Ok(result) = self.mesh_job_receiver.try_recv() {
        //     self.render_state.upload_chunk_mesh(
        //         (result.chunk_pos.x, result.chunk_pos.y, result.chunk_pos.z),
        //         result.mesh
        //     );
        //     world_updated = true;
        // }

        
        let mut processed = 0usize;
        let max_results_per_frame = 1;
        {
            //time_scope!("receive + upload mesh");
            while processed < max_results_per_frame {
                match self.mesh_job_receiver.try_recv() {
                    Ok(result) => {
                        println!("Received chunk column mesh: {:?}", result.column_pos);
                        self.render_state.upload_column_meshes(result);
                        /*self.render_state.upload_chunk_mesh(
                            (result.chunk_pos.x, result.chunk_pos.y, result.chunk_pos.z),
                            result.mesh
                        );*/
                        processed += 1;
                    }
                    Err(_) => {
                        break;
                    }
                }
            }
        }

        /*if world_updated {
            time_scope!("update world mesh buffer");
            //let now = Instant::now();
            self.render_state.update_world_mesh_buffer();

            //let res = now.elapsed().as_millis();
            //println!("MeshBufferUpdate : {:?}", res);
        }*/

        {
            let player = self.world.ecs.first_entity_with::<PlayerTag>();
            if let Some(player_debug_inv) = self.world.ecs.get_component::<DebugInv>(player.unwrap()) {
                self.ui_state.debug_inv = Some(player_debug_inv.clone());
            }
        }
        {
            //time_scope!("wgpu redner");
            self.window.request_redraw();
            self.render_state.render(&mut self.ui_state, &self.window)
        }
    }

    fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            (KeyCode::Backquote, true) => {
                self.toggle_debug();
            }
            _ => {
                self.world.handle_key(code, is_pressed);
            }
        }
    }

    fn handle_mouse_moved(&mut self, mouse_dx: f64, mouse_dy: f64) {
        if self.ui_state.debug_enabled {
            return;
        }
        self.world.handle_mouse_movement(mouse_dx, mouse_dy);
    }

    fn handle_mouse_wheel_delta(&mut self, delta: MouseScrollDelta) {
        if self.ui_state.debug_enabled {
            return;
        }
        match delta {
            MouseScrollDelta::LineDelta(x, y) => self.world.handle_scroll_delta(y),
            MouseScrollDelta::PixelDelta(physical_position) => {
                return;
            }
        }
    }

    fn handle_mouse_key(&mut self, _event_loop: &ActiveEventLoop, key_state: ElementState, button: MouseButton) {
        if self.ui_state.debug_enabled {
            return;
        }
        self.world.handle_mouse_key(button, key_state);
    }

    fn update(&mut self, dt: Duration) {
        //self.camera_controller.update_camera(&mut self.camera, dt);
        self.world.update(dt);

        let player_cam = self.world.ecs
            .get_component::<FpsCamera>(self.world.ecs.first_entity_with::<PlayerTag>().unwrap())
            .unwrap();
        //println!("Player position: {:?}", player_cam.position.to_debug_string());

        if self.ui_state.debug_enabled {
            self.ui_state.debug_options.update_data(DebugData::PlayerPos, player_cam.position.to_debug_string());
            self.ui_state.debug_options.update_data(
                DebugData::LoadedChunks,
                self.world.chunk_manager.loaded_chunk_count().to_string()
            );
        }

        self.render_state.camera_uniform.update_view_proj(&player_cam, &self.projection);
        self.render_state.queue.write_buffer(
            &self.render_state.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.render_state.camera_uniform])
        );
    }

    fn change_window_title(&self, new_title: String) {
        self.window.set_title(&new_title);
    }

    fn toggle_debug(&mut self) {
        self.ui_state.debug_enabled = !self.ui_state.debug_enabled;

        if !self.ui_state.debug_enabled {
            let _ = self.window.set_cursor_grab(winit::window::CursorGrabMode::Confined);
            self.window.set_cursor_visible(false);
        } else {
            let _ = self.window.set_cursor_grab(winit::window::CursorGrabMode::None);
            self.window.set_cursor_visible(true);
        }

        println!("Debugging toggled: {}", self.ui_state.debug_enabled);

        println!("Chunks loaded: {}", self.world.chunk_manager.loaded_chunk_count());
        println!("Chunks meshed: {}", self.render_state.get_meshed_chunks_count()); //world.chunk_manager.meshed_chunk_count());
        println!("Vertex count: {}", self.render_state.get_vertex_count());
    }
}

pub struct App {
    state: Option<State>,
    fps: fps::FpsCounter,

    last_update: Instant,
    last_render: Instant,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: None,
            fps: fps::FpsCounter::new(),
            last_render: Instant::now(),
            last_update: Instant::now(),
        }
    }
}

impl ApplicationHandler<State> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
        //window.set_cursor_grab(winit::window::CursorGrabMode::Confined);
        //window.set_cursor_visible(false);
        self.state = Some(pollster::block_on(State::new(window)).unwrap());
    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event: State) {
        self.state = Some(event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: winit::window::WindowId, event: WindowEvent) {
        let state = match &mut self.state {
            Some(canvas) => canvas,
            None => {
                return;
            }
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last_render;
                self.last_render = now;

                state.update(dt);

                match state.render() {
                    Ok(_) => {}
                    // Reconfigure the surface if it's lost or outdated
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        let size = state.window.inner_size();
                        state.resize(size.width, size.height);
                    }
                    Err(e) => {
                        log::error!("Unable to render {}", e);
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event: KeyEvent { physical_key: PhysicalKey::Code(code), state: key_state, .. },
                ..
            } => state.handle_key(event_loop, code, key_state.is_pressed()),
            WindowEvent::MouseInput { device_id, state: mouse_state, button } =>
                state.handle_mouse_key(event_loop, mouse_state, button),
            //WindowEvent::CursorMoved { device_id, position } => state.handle_mouse_moved(position),
            _ => {}
        }

        state.render_state.gui.handle_input(&mut state.window, &event);
        self.fps.update();
        state.ui_state.debug_options.update_data(DebugData::Fps, self.fps.current_fps().to_debug_string());
        if self.fps.should_update_window_title() {
            if let Some(state) = &self.state {
                state.change_window_title(format!("WGPU App - FPS: {:.1}", self.fps.current_fps()));
            }
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, device_id: DeviceId, event: DeviceEvent) {
        let state = match &mut self.state {
            Some(canvas) => canvas,
            None => {
                return;
            }
        };

        if let DeviceEvent::MouseMotion { delta } = event {
            state.handle_mouse_moved(delta.0, delta.1);
        }
        if let DeviceEvent::MouseWheel { delta } = event {
            state.handle_mouse_wheel_delta(delta);
        }
    }
}

pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::with_user_event().build()?;
    let mut app = App::new();
    event_loop.run_app(&mut app)?;

    Ok(())
}

struct Instance {
    position: cgmath::Vector3<f32>,
    rotation: cgmath::Quaternion<f32>,
}
impl Instance {
    fn to_raw(&self) -> InstanceRaw {
        InstanceRaw {
            model: (cgmath::Matrix4::from_translation(self.position) * cgmath::Matrix4::from(self.rotation)).into(),
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct InstanceRaw {
    model: [[f32; 4]; 4],
}
impl InstanceRaw {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        use std::mem;
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
            // We need to switch from using a step mode of Vertex to Instance
            // This means that our shaders will only change to use the next
            // instance when the shader starts processing a new instance
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                // A mat4 takes up 4 vertex slots as it is technically 4 vec4s. We need to define a slot
                // for each vec4. We'll have to reassemble the mat4 in the shader.
                wgpu::VertexAttribute {
                    offset: 0,
                    // While our vertex shader only uses locations 0, and 1 now, in later tutorials, we'll
                    // be using 2, 3, and 4, for Vertex. We'll start at slot 5, not conflict with them later
                    shader_location: 5,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 4]>() as wgpu::BufferAddress,
                    shader_location: 6,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 8]>() as wgpu::BufferAddress,
                    shader_location: 7,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 12]>() as wgpu::BufferAddress,
                    shader_location: 8,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}
