use std::sync::Arc;
use cgmath::{ Vector3, prelude::* };
use wgpu::util::DeviceExt;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalPosition,
    event::*,
    event_loop::{ ActiveEventLoop, EventLoop },
    keyboard::{ KeyCode, PhysicalKey },
    platform::windows::Color,
    window::Window,
};
use std::time::{ Instant, Duration };

use crate::{
    block::{ BLOCK_REGISTRY, Block, BlockData },
    camera::{ Camera, FpsCamera, FpsCameraController, Projection },
    chunk::{ Chunk, Side },
    chunk_manager::ChunkManager,
    debug::{DebugData, DebugOptions, ToDebugString},
    fps::FpsCounter,
    gui::EguiRenderer,
    player::{ Player, input_handler },
    render::{ MeshData, RenderState },
    world_generator::WorldGenerator,
};

mod texture;
mod chunk;
mod block;
mod render;
mod camera;
mod fps;
mod chunk_manager;
mod world_generator;
mod player;
mod gui;
mod debug;

// color: [0.5, 0.0, 0.5],

/*const TEST_VERTICES: &[Vertex] = &[
    // Changed
    Vertex {
        position: [-0.0868241, 0.49240386, 0.0],
        tex_coords: [0.4131759, 0.00759614],
        color: [0.5, 0.0, 0.5],
    }, // A
    Vertex {
        position: [-0.49513406, 0.06958647, 0.0],
        tex_coords: [0.0048659444, 0.43041354],
        color: [0.5, 0.0, 0.5],
    }, // B
    Vertex {
        position: [-0.21918549, -0.44939706, 0.0],
        tex_coords: [0.28081453, 0.949397],
        color: [0.5, 0.0, 0.5],
    }, // C
    Vertex {
        position: [0.35966998, -0.3473291, 0.0],
        tex_coords: [0.85967, 0.84732914],
        color: [0.5, 0.0, 0.5],
    }, // D
    Vertex {
        position: [0.44147372, 0.2347359, 0.0],
        tex_coords: [0.9414737, 0.2652641],
        color: [0.5, 0.0, 0.5],
    }, // E
];

const TEST_INDICES: &[u16] = &[0, 1, 4, 1, 2, 4, 2, 3, 4];*/

// const NUM_INSTANCES_PER_ROW: u32 = 10;
// const INSTANCE_DISPLACEMENT: cgmath::Vector3<f32> = cgmath::Vector3::new(
//     (NUM_INSTANCES_PER_ROW as f32) * 0.5,
//     0.0,
//     (NUM_INSTANCES_PER_ROW as f32) * 0.5
// );

/*struct CameraController {
    speed: f32,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
}

impl CameraController {
    fn new(speed: f32) -> Self {
        Self {
            speed,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
        }
    }
    fn handle_key(&mut self, key: KeyCode, is_pressed: bool) {
        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.is_forward_pressed = is_pressed;
            }
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                self.is_left_pressed = is_pressed;
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.is_backward_pressed = is_pressed;
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                self.is_right_pressed = is_pressed;
            }
            _ => {}
        }
    }
    fn update_camera(&self, camera: &mut Camera) {
        use cgmath::InnerSpace;
        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.magnitude();

        // Prevents glitching when the camera gets too close to the
        // center of the scene.
        if self.is_forward_pressed && forward_mag > self.speed {
            camera.eye += forward_norm * self.speed;
        }
        if self.is_backward_pressed {
            camera.eye -= forward_norm * self.speed;
        }

        let right = forward_norm.cross(camera.up);

        // Redo radius calc in case the forward/backward is pressed.
        let forward = camera.target - camera.eye;
        let forward_mag = forward.magnitude();

        if self.is_right_pressed {
            // Rescale the distance between the target and the eye so
            // that it doesn't change. The eye, therefore, still
            // lies on the circle made by the target and eye.
            camera.eye = camera.target - (forward + right * self.speed).normalize() * forward_mag;
        }
        if self.is_left_pressed {
            camera.eye = camera.target - (forward - right * self.speed).normalize() * forward_mag;
        }
    }
}*/

struct World {
    chunk_manager: ChunkManager,
}

impl World {
    fn place_block(&mut self, pos: (i32, i32, i32), block: Block) {
        let (x, y, z) = pos;
        self.chunk_manager.set_block_global(x, y, z, block);
    }

    fn remove_block(&mut self, pos: (i32, i32, i32)) {
        let (x, y, z) = pos;
        self.chunk_manager.set_block_global(x, y, z, Block::Empty);
    }
}

pub struct State {
    render_state: RenderState,
    window: Arc<Window>,

    player: Player,
    //camera: FpsCamera,
    projection: Projection,
    //camera_controller: FpsCameraController,

    debug_options: debug::DebugOptions,
    background_colour: wgpu::Color,

    world: World,

    //chunk: Chunk,
}

impl State {
    // We don't need this to be async right now,
    // but we will in the next tutorial
    async fn new(window: Arc<Window>) -> anyhow::Result<State> {
        window.set_cursor_grab(winit::window::CursorGrabMode::Confined);
        window.set_cursor_visible(false);
        let size = window.inner_size();

        /*let mut chunk = Chunk::default();
        chunk.generate_data();

        let result = chunk.get_mesh();

        let mut verticies = Vec::new();
        let mut indicies = Vec::new();

        for face in result.iter() {
            let block = face.block();
            let block_data = face.block_data();

            let face_indicies = face.indices(verticies.len() as u32);
            indicies.extend_from_slice(&face_indicies);

            let face_verticies = face.positions(1.0).map(|pos| Vertex {
                position: pos,
                color: block_data.base_colour,
                tex_coords: [0.0, 0.0],
            });
            verticies.extend_from_slice(&face_verticies);
        }*/

        /*let camera = Camera {
            eye: (0.0, 10.0, 2.0).into(),
            target: (8.0, 8.0, 0.0).into(),
            up: cgmath::Vector3::unit_y(),
            aspect: (size.width as f32) / (size.height as f32),
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        };*/

        let world_generator = WorldGenerator::new(123);

        let mut chunk_manager = ChunkManager::new(world_generator);

        let initial_gen_size = 16;
        let half_gen_size = initial_gen_size / 2;
        for x in -half_gen_size..half_gen_size {
            for y in -half_gen_size..half_gen_size {
                for z in -half_gen_size..half_gen_size {
                    chunk_manager.load_chunk((x, y, z));
                }
            }
        }

        /*chunk_manager.load_chunk((0, 0, 1));
        chunk_manager.load_chunk((0, 0, -1));
        chunk_manager.load_chunk((1, 0, 0));
        chunk_manager.load_chunk((-1, 0, 0));
        chunk_manager.load_chunk((1, 0, 1));
        chunk_manager.load_chunk((1, 0, -1));
        chunk_manager.load_chunk((-1, 0, 1));
        chunk_manager.load_chunk((-1, 0, -1));*/
        let world = World {
            chunk_manager,
        };

        let camera = camera::FpsCamera::new((0.0, 5.0, 10.0), cgmath::Deg(-90.0), cgmath::Deg(-20.0));
        let projection = camera::Projection::new(size.width, size.height, cgmath::Deg(45.0), 0.1, 1000.0);
        let camera_controller = camera::FpsCameraController::new(6.0, 1.2);
        let player = Player::new(camera, camera_controller);

        //let camera_controller = CameraController::new(0.08);
        let background_colour = wgpu::Color {
            r: 0.1,
            g: 0.2,
            b: 0.3,
            a: 1.0,
        };

        let debug = DebugOptions::default();

        match RenderState::new(&window, &player.camera, &projection).await {
            Ok(render_state) => {
                Ok(Self {
                    render_state,
                    window,
                    player,
                    //camera,
                    projection,
                    //camera_controller,

                    debug_options: debug,
                    background_colour,
                    world,
                    //chunk,
                })
            }
            Err(_) => todo!(),
        }
    }

    pub fn resize(&mut self, width: u32, height: u32 /*, queue: &wgpu::Queue*/) {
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
        let dirty = self.world.chunk_manager.take_dirty_chunks();

        let mut updated_chunks = Vec::new();
        for pos in dirty {
            if let Some(mesh_data) = self.world.chunk_manager.build_chunk_mesh(pos) {
                updated_chunks.push((pos, mesh_data));
            }

            /*if let Some(chunk) = self.world.chunk_manager.get_chunk(pos) {
                // let mesh_data = MeshData::from_quad_groups(chunk.get_mesh(), pos);

                //self.render_state.upload_chunk_mesh(pos, &mesh_data);
            }*/
        }

        for updated_chunk in updated_chunks {
            self.render_state.upload_chunk_mesh(updated_chunk.0, &updated_chunk.1);
        }

        self.window.request_redraw();

        self.render_state.render(&mut self.debug_options, &self.window)
    }

    fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            (KeyCode::Backquote, true) => {
                self.toggle_debug();
            }
            _ => {
                self.player.handle_key(&mut self.world, code, is_pressed);
            }
        }
    }

    fn handle_mouse_moved(&mut self, mouse_dx: f64, mouse_dy: f64) {
        if(self.debug_options.debug_enabled){ return;}
        self.player.handle_mouse_movement(&mut self.world, mouse_dx, mouse_dy);
    }
    fn handle_mouse_key(&mut self, event_loop: &ActiveEventLoop, key_state: ElementState, button: MouseButton) {
        if(self.debug_options.debug_enabled){ return;}
        self.player.handle_mouse_key(&mut self.world, button, key_state);
    }

    fn update(&mut self, dt: Duration) {
        //self.camera_controller.update_camera(&mut self.camera, dt);
        self.player.update(dt);
        
        if self.debug_options.debug_enabled {
            self.debug_options.update_data(DebugData::PlayerPos, self.player.camera.position.to_debug_string());
            self.debug_options.update_data(DebugData::LoadedChunks, self.world.chunk_manager.loaded_chunk_count().to_string());
        }


        self.render_state.camera_uniform.update_view_proj(&self.player.camera, &self.projection);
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
        self.debug_options.debug_enabled = !self.debug_options.debug_enabled;

        if !self.debug_options.debug_enabled {
            let _ = self.window.set_cursor_grab(winit::window::CursorGrabMode::Confined);
            self.window.set_cursor_visible(false);
        } else {
            let _ = self.window.set_cursor_grab(winit::window::CursorGrabMode::None);
            self.window.set_cursor_visible(true);

        }

        println!("Debugging toggled: {}", self.debug_options.debug_enabled);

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
        Self { state: None, fps: fps::FpsCounter::new(), last_render: Instant::now(), last_update: Instant::now() }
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
        state.debug_options.update_data(DebugData::Fps, self.fps.current_fps().to_debug_string());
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
        match event {
            DeviceEvent::MouseMotion { delta } => {
                state.handle_mouse_moved(delta.0, delta.1);
            }
            _ => {}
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
