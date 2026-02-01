use std::{ collections::HashMap, sync::Arc };

use egui_wgpu::ScreenDescriptor;
use glam::Vec3;
use wgpu::{ Color, SurfaceTexture, util::DeviceExt };
use winit::window::Window;

use crate::{
    camera::{ CameraUniform, FpsCamera, Projection },
    chunk::QuadGroups,
    chunk_manager::ChunkWithNeighbours,
    debug_data::DebugData,
    gui::{ EguiRenderer, debug_gui, hotbar_ui },
    mesher::ColumnMeshResult,
    texture,
    ui_state::UiState,
};

pub struct RenderState {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub is_surface_configured: bool,

    pub opaque_render_pipeline: wgpu::RenderPipeline,
    pub transparent_render_pipeline: wgpu::RenderPipeline,
    pub debug_pipeline: wgpu::RenderPipeline,

    pub diffuse_bind_group: wgpu::BindGroup,
    //pub diffuse_texture: texture::Texture,
    pub depth_texture: texture::Texture,

    pub camera_uniform: CameraUniform,
    pub camera_buffer: wgpu::Buffer,
    pub camera_bind_group: wgpu::BindGroup,

    pub render_toggles: RenderTogglesUniform,
    pub render_toggles_buffer: wgpu::Buffer,
    pub render_toggles_bind_group: wgpu::BindGroup,

    // pub chunk_meshes: HashMap<(i32, i32, i32), ChunkMesh>,
    pub chunk_meshes: HashMap<(i32, i32, i32), MeshData>,
    pub column_buffers: HashMap<(i32, i32), ChunkColumnMeshBuffer>,
    //pub world_mesh_buffers: Option<WorldMeshBuffers>,
    pub gui: EguiRenderer,
}

impl RenderState {
    pub async fn new(window: &Arc<Window>, camera: &FpsCamera, projection: &Projection) -> anyhow::Result<RenderState> {
        let size = window.inner_size();

        // The instance is a handle to our GPU
        // BackendBit::PRIMARY => Vulkan + Metal + DX12 + Browser WebGPU
        let instance = wgpu::Instance::new(
            &(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::PRIMARY,
                ..Default::default()
            })
        );

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = instance.request_adapter(
            &(wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
        ).await?;

        let (device, queue) = adapter.request_device(
            &(wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::POLYGON_MODE_LINE,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                // WebGL doesn't support all of wgpu's features, so if
                // we're building for the web we'll have to disable some.
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
        ).await?;

        let surface_caps = surface.get_capabilities(&adapter);
        // Shader code in this tutorial assumes an sRGB surface texture. Using a different
        // one will result in all the colors coming out darker. If you want to support non
        // sRGB surfaces, you'll need to account for that when drawing to the frame.
        let surface_format = surface_caps.formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let diffuse_bytes = include_bytes!("../assets/block_sprites_1.png");
        let diffuse_texture = texture::Texture
            ::from_bytes(&device, &queue, diffuse_bytes, "block_sprites_1.png")
            .unwrap();

        let texture_bind_group_layout = device.create_bind_group_layout(
            &(wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        // This should match the filterable field of the
                        // corresponding Texture entry above.
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: Some("texture_bind_group_layout"),
            })
        );

        let diffuse_bind_group = device.create_bind_group(
            &(wgpu::BindGroupDescriptor {
                layout: &texture_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&diffuse_texture.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&diffuse_texture.sampler),
                    },
                ],
                label: Some("diffuse_bind_group"),
            })
        );

        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_proj(&camera, &projection);

        let camera_buffer = device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Camera Buffer"),
                contents: bytemuck::cast_slice(&[camera_uniform]),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        );

        let camera_bind_group_layout = device.create_bind_group_layout(
            &(wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
                label: Some("camera_bind_group_layout"),
            })
        );

        let camera_bind_group = device.create_bind_group(
            &(wgpu::BindGroupDescriptor {
                layout: &camera_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: camera_buffer.as_entire_binding(),
                    },
                ],
                label: Some("camera_bind_group"),
            })
        );

        let render_toggles = RenderTogglesUniform::new();

        let render_toggles_buffer = device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Render Toggles Buffer"),
                contents: bytemuck::cast_slice(&[render_toggles]),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        );

        let toggles_bind_group_layout = device.create_bind_group_layout(
            &(wgpu::BindGroupLayoutDescriptor {
                label: Some("toggles_bind_group_layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT, // AO used in fragment
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            })
        );

        let toggles_bind_group = device.create_bind_group(
            &(wgpu::BindGroupDescriptor {
                label: Some("toggles_bind_group"),
                layout: &toggles_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: render_toggles_buffer.as_entire_binding(),
                    },
                ],
            })
        );

        let depth_texture = texture::Texture::create_depth_texture(&device, &config, "depth_texture");

        let render_pipeline_layout = device.create_pipeline_layout(
            &(wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[
                    &texture_bind_group_layout,
                    &camera_bind_group_layout,
                    &toggles_bind_group_layout,
                ],
                // bind_group_layouts: &[&screen_bind_group_layout],
                push_constant_ranges: &[],
            })
        );

        let vertex_buffers = [Vertex::desc()];

        let targets_opaque = [
            Some(wgpu::ColorTargetState {
                format: config.format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            }),
        ];
        let opaque_desc = base_pipeline_descriptor(
            "Opaque Pipeline",
            &render_pipeline_layout,
            &shader,
            config.format,
            &vertex_buffers,
            &targets_opaque
        );

        // Transparent
        let targets_transparent = [
            Some(wgpu::ColorTargetState {
                format: config.format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            }),
        ];
        let mut transparent_desc = base_pipeline_descriptor(
            "Transparent Pipeline",
            &render_pipeline_layout,
            &shader,
            config.format,
            &vertex_buffers,
            &targets_transparent
        );
        transparent_desc.depth_stencil.as_mut().unwrap().depth_write_enabled = false;
        transparent_desc.depth_stencil.as_mut().unwrap().depth_compare = wgpu::CompareFunction::LessEqual;

        // Debug
        let mut debug_desc = base_pipeline_descriptor(
            "Debug Pipeline",
            &render_pipeline_layout,
            &shader,
            config.format,
            &vertex_buffers,
            &targets_transparent // reuse alpha blend target
        );
        debug_desc.primitive.polygon_mode = wgpu::PolygonMode::Line;

        // Create pipelines
        let opaque_render_pipeline = device.create_render_pipeline(&opaque_desc);
        let transparent_render_pipeline = device.create_render_pipeline(&transparent_desc);
        let debug_pipeline = device.create_render_pipeline(&debug_desc);

        /*let debug_render_pipeline = device.create_render_pipeline(
            &(wgpu::RenderPipelineDescriptor {
                label: Some("Render Pipeline"),
                layout: Some(&render_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"), // 1.
                    buffers: &[], // 2.
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    // 3.
                    module: &shader,
                    entry_point: Some("fs_debug_main"),
                    targets: &[
                        Some(wgpu::ColorTargetState {
                            // 4.
                            format: config.format,
                            blend: Some(wgpu::BlendState::REPLACE),
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                    ],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList, // 1.
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw, // 2.
                    cull_mode: Some(wgpu::Face::Back),
                    // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
                    polygon_mode: wgpu::PolygonMode::Fill,
                    // Requires Features::DEPTH_CLIP_CONTROL
                    unclipped_depth: false,
                    // Requires Features::CONSERVATIVE_RASTERIZATION
                    conservative: false,
                },
                depth_stencil: None, // 1.
                multisample: wgpu::MultisampleState {
                    count: 1, // 2.
                    mask: !0, // 3.
                    alpha_to_coverage_enabled: false, // 4.
                },
                multiview: None, // 5.
                cache: None, // 6.
            })
        );*/

        //let num_indices = INDICES.len() as u32;
        // let num_indices = 0; // indicies.len() as u32;

        let chunk_meshes = [].into();

        let gui = EguiRenderer::new(
            &device, // wgpu Device
            config.format, // TextureFormat
            None, // this can be None
            1, // samples
            &window, // winit Window
            &diffuse_texture.view
        );

        Ok(RenderState {
            surface,
            device,
            queue,
            config,
            is_surface_configured: false,

            depth_texture,
            opaque_render_pipeline,
            transparent_render_pipeline,
            debug_pipeline,

            diffuse_bind_group,
            // diffuse_texture,
            camera_uniform,
            camera_buffer,
            camera_bind_group,

            render_toggles,
            render_toggles_buffer,
            render_toggles_bind_group: toggles_bind_group,

            chunk_meshes,
            //world_mesh_buffers: None,
            column_buffers: [].into(),

            gui,
        })
    }

    pub fn render(
        &mut self,
        ui_state: &mut UiState,
        window: &Window,
        camera_render_data: Option<CameraRenderData>
    ) -> Result<(), wgpu::SurfaceError> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let (output, mut encoder, view) = self.render_setup();

        if !self.column_buffers.is_empty() {
            self.render_world(&mut encoder, &view, ui_state, &camera_render_data);
        }

        self.draw_gui(ui_state, &window, &mut encoder, &view);
        self.end_frame(encoder, output);

        Ok(())
    }

    fn render_setup(&mut self) -> (SurfaceTexture, wgpu::CommandEncoder, wgpu::TextureView) {
        let output = self.surface.get_current_texture().expect("Failed to acquire next swap chain texture");
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let encoder = self.device.create_command_encoder(
            &(wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            })
        );
        (output, encoder, view)
    }

    fn render_world(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        ui_state: &UiState,
        camera_render_data: &Option<CameraRenderData>
    ) {
        let background_colour = Color {
            r: 0.7,
            g: 0.7,
            b: 0.8,
            a: 1.0,
        };

        let mut render_pass = encoder.begin_render_pass(
            &(wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(background_colour),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture.view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            })
        );

        if !ui_state.debug_options.show_wire_frames() {
            render_pass.set_pipeline(&self.opaque_render_pipeline);
        } else {
            render_pass.set_pipeline(&self.debug_pipeline);
        }
        self.queue.write_buffer(&self.render_toggles_buffer, 0, bytemuck::cast_slice(&[self.render_toggles]));

        render_pass.set_bind_group(0, &self.diffuse_bind_group, &[]);
        render_pass.set_bind_group(1, &self.camera_bind_group, &[]);
        render_pass.set_bind_group(2, &self.render_toggles_bind_group, &[]);

        let (cam_pos, flat_fwd) = match camera_render_data {
            Some(rd) => (rd.position, glam::Vec3::new(rd.forward.x, 0.0, rd.forward.z).normalize_or_zero()),
            None => {
                return;
            }
        };

        let mut visible: Vec<(&ChunkColumnMeshBuffer, f32)> = Vec::new();

        for (_pos, col) in self.column_buffers.iter() {
            if
                !is_visible_column_flat(
                    cam_pos,
                    glam::Vec3::new(flat_fwd.x, 0.0, flat_fwd.z).normalize_or_zero(),
                    col.center
                )
            {
                continue;
            }

            // Sort key for transparency:
            // distance along camera forward (higher = further in front)
            let depth = (col.center - cam_pos).dot(flat_fwd);
            visible.push((col, depth));
        }

        visible.sort_unstable_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        for (column_buffer, _depth) in &visible {
            if
                !is_visible_column_flat(cam_pos, flat_fwd, column_buffer.center) ||
                column_buffer.opaque_index_count == 0
            {
                continue;
            }
            render_pass.set_vertex_buffer(0, column_buffer.opaque_vertex_buffer.slice(..));
            render_pass.set_index_buffer(column_buffer.opaque_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..column_buffer.opaque_index_count, 0, 0..1);
        }

        if ui_state.debug_options.feature_toggles.render_transparent_blocks == false {
            return;
        }

        if !ui_state.debug_options.show_wire_frames() {
            render_pass.set_pipeline(&self.transparent_render_pipeline);
        } else {
            render_pass.set_pipeline(&self.debug_pipeline);
        }
        for (column_buffer, _depth) in &visible {
            if !is_visible_column_flat(cam_pos, flat_fwd, column_buffer.center) {
                continue;
            }

            if column_buffer.transparent_index_count > 0 {
                render_pass.set_vertex_buffer(0, column_buffer.transparent_vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    column_buffer.transparent_index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32
                );
                render_pass.draw_indexed(0..column_buffer.transparent_index_count, 0, 0..1);
            }
        }
    }

    fn draw_gui(
        &mut self,
        ui_state: &mut UiState,
        window: &Window,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView
    ) {
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: window.scale_factor() as f32,
        };

        //let player_debug_inv = self

        // ---- Gather render-state data BEFORE borrowing self.gui mutably ----
        let debug_enabled = ui_state.debug_enabled;
        let vertex_count = if debug_enabled { self.get_vertex_count() } else { 0 };
        let meshed_chunks = if debug_enabled { self.get_meshed_chunks_count() } else { 0 };

        // If you need to update DebugOptions, do it here too (still no gui borrow)
        if debug_enabled {
            ui_state.debug_options.update_data(DebugData::VertexCount, vertex_count.to_string());
            ui_state.debug_options.update_data(DebugData::MeshedChunks, meshed_chunks.to_string());
        }
        let atlas_tex = self.gui.atlas_id;

        let mut set_ao = |x| self.render_toggles.set_ao_enabled(x);

        self.gui.draw(&self.device, &self.queue, encoder, window, view, &screen_descriptor, |ctx| {
            if debug_enabled {
                debug_gui(ctx, ui_state, &mut set_ao);
            }
            hotbar_ui(ctx, atlas_tex, ui_state);
        });
    }

    fn end_frame(&mut self, encoder: wgpu::CommandEncoder, output: SurfaceTexture) {
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }

    pub fn upload_column_meshes(&mut self, mesh_result: ColumnMeshResult) {
        let mut opaque_vertices = Vec::new();
        let mut opaque_indices = Vec::new();
        let mut opaque_vertex_offset = 0u32;

        let mut transparent_vertices = Vec::new();
        let mut transparent_indices = Vec::new();
        let mut transparent_offset = 0u32;

        for (y, mesh) in mesh_result.meshs {
            opaque_vertices.extend_from_slice(&mesh.opaque_vertices);

            // Append indices with offset
            for &i in &mesh.opaque_indices {
                opaque_indices.push(i + opaque_vertex_offset);
            }

            // Move offset to next position
            opaque_vertex_offset += mesh.opaque_vertices.len() as u32;

            transparent_vertices.extend_from_slice(&mesh.transparent_vertices);

            for &i in &mesh.transparent_indices {
                transparent_indices.push(i + transparent_offset);
            }

            transparent_offset += mesh.transparent_vertices.len() as u32;

            self.chunk_meshes.insert((mesh_result.column_pos.x, y, mesh_result.column_pos.y), mesh);
        }

        let opaque_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Opaque Vertex Buffer"),
                contents: bytemuck::cast_slice(&opaque_vertices),
                usage: wgpu::BufferUsages::VERTEX,
            })
        );

        let opaque_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Opaque Index Buffer"),
                contents: bytemuck::cast_slice(&opaque_indices),
                usage: wgpu::BufferUsages::INDEX,
            })
        );

        let transparent_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Transparent Vertex Buffer"),
                contents: bytemuck::cast_slice(&transparent_vertices),
                usage: wgpu::BufferUsages::VERTEX,
            })
        );

        let transparent_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Transparent Index Buffer"),
                contents: bytemuck::cast_slice(&transparent_indices),
                usage: wgpu::BufferUsages::INDEX,
            })
        );

        // Store
        self.column_buffers.insert((mesh_result.column_pos.x, mesh_result.column_pos.y), ChunkColumnMeshBuffer {
            opaque_vertex_buffer,
            opaque_index_buffer,
            opaque_index_count: opaque_indices.len() as u32,
            opaque_vertex_count: opaque_vertices.len() as u32,
            transparent_vertex_buffer,
            transparent_index_buffer,
            transparent_index_count: transparent_indices.len() as u32,
            transparent_vertex_count: transparent_vertices.len() as u32,

            center: column_world_center(mesh_result.column_pos.x, mesh_result.column_pos.y),
        });
    }

    pub fn get_meshed_chunks_count(&self) -> usize {
        self.chunk_meshes.len()
    }
    pub fn get_vertex_count(&self) -> usize {
        let x: u32 = self.column_buffers
            .iter()
            .map(|b| b.1.opaque_index_count + b.1.transparent_index_count)
            .sum();
        return x as usize;
    }
}

fn column_world_center(cx: i32, cz: i32) -> glam::Vec3 {
    let s = crate::chunk::Chunk::CHUNK_WIDTH as f32; // 16.0
    glam::Vec3::new(
        ((cx as f32) + 0.5) * s, // middle of the column in x
        0.0, // y doesn't matter for front test
        ((cz as f32) + 0.5) * s
    )
}

#[allow(dead_code)]
fn is_in_front(camera_pos: glam::Vec3, camera_forward: glam::Vec3, col_center: glam::Vec3) -> bool {
    let flat_fwd = glam::Vec3::new(camera_forward.x, 0.0, camera_forward.z).normalize_or_zero();
    is_in_front_flat(camera_pos, flat_fwd, col_center)
}

fn is_in_front_flat(camera_pos: glam::Vec3, camera_forward_flat: glam::Vec3, col_center: glam::Vec3) -> bool {
    let to = col_center - camera_pos;
    let to_dir = glam::Vec3::new(to.x, 0.0, to.z).normalize_or_zero(); // ignore vertical if you want
    let fwd = camera_forward_flat;
    fwd.dot(to_dir) > 0.0 // or 0.2 / 0.5 etc
}

fn is_visible_column_flat(cam_pos: glam::Vec3, flat_fwd: glam::Vec3, center: glam::Vec3) -> bool {
    // Always draw nearby (buffer around player)
    let near_dist2 = 32.0 * 32.0;
    if (cam_pos - center).length_squared() < near_dist2 {
        return true;
    }

    // Front cull
    is_in_front_flat(cam_pos, flat_fwd, center)
}
#[allow(dead_code)]
fn is_visible_column(cam_pos: glam::Vec3, cam_fwd: glam::Vec3, center: glam::Vec3) -> bool {
    // Always draw nearby (buffer around player)
    let near_dist2 = 32.0 * 32.0;
    if (cam_pos - center).length_squared() < near_dist2 {
        return true;
    }

    // Front cull
    is_in_front(cam_pos, cam_fwd, center)
}

pub struct CameraRenderData {
    pub forward: Vec3,
    pub position: Vec3,
}

fn base_pipeline_descriptor<'a>(
    label: &'a str,
    layout: &'a wgpu::PipelineLayout,
    shader: &'a wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    vertex_buffers: &'a [wgpu::VertexBufferLayout<'a>],
    targets: &'a [Option<wgpu::ColorTargetState>]
) -> wgpu::RenderPipelineDescriptor<'a> {
    let _ = format;
    wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: vertex_buffers,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: texture::Texture::DEPTH_FORMAT,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview: None,
        cache: None,
    }
}
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
    tex_coords: [f32; 2],
    light: f32,
}

impl Vertex {
    const ATTRIBS: [
        wgpu::VertexAttribute;
        4
    ] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32];
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

pub struct MeshData {
    opaque_vertices: Vec<Vertex>,
    pub opaque_indices: Vec<u32>,

    transparent_vertices: Vec<Vertex>,
    pub transparent_indices: Vec<u32>,
}

impl MeshData {
    pub fn from_quad_groups(
        quad_groups: &QuadGroups,
        chunk_pos: (i32, i32, i32),
        chunk_with_neighbours: ChunkWithNeighbours //chunk: &Chunk,
        //neighbours: &NeighbourChunks
    ) -> Self {
        const CHUNK_SIZE: f32 = 16.0;
        let chunk_offset = [
            (chunk_pos.0 as f32) * CHUNK_SIZE,
            (chunk_pos.1 as f32) * CHUNK_SIZE,
            (chunk_pos.2 as f32) * CHUNK_SIZE,
        ];

        let mut opaque_vertices = Vec::new();
        let mut opaque_indices = Vec::new();

        let mut transparent_vertices = Vec::new();
        let mut transparent_indices = Vec::new();

        for face in quad_groups.iter_with_ao(&chunk_with_neighbours) {
            //let block = face.block();
            let block_data = face.block_data();

            let face_tex_coords = block_data.get_face_tex_coords(&face.side.axis, &face.side.positive);

            let vertices = if face.is_transparent() { &mut transparent_vertices } else { &mut opaque_vertices };
            let indices = if face.is_transparent() { &mut transparent_indices } else { &mut opaque_indices };

            let face_indicies = face.indices(vertices.len() as u32);
            indices.extend_from_slice(&face_indicies);

            let face_verticies: [Vertex; 4] = face
                .positions(1.0)
                .iter()
                .enumerate()
                .map(|(i, pos)| {
                    let position: [f32; 3] = [
                        pos[0] + chunk_offset[0],
                        pos[1] + chunk_offset[1],
                        pos[2] + chunk_offset[2],
                    ];
                    let light = match face.aos[i] {
                        0 => 0.4,
                        1 => 0.6,
                        2 => 0.8,
                        _ => 1.0,
                    };

                    Vertex {
                        position: position,
                        color: block_data.base_colour,
                        tex_coords: face_tex_coords[i],
                        light: light,
                    }
                })
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            vertices.extend_from_slice(&face_verticies);
        }

        Self {
            opaque_vertices,
            opaque_indices,
            transparent_vertices,
            transparent_indices,
        }
    }
}
#[allow(dead_code)]
pub struct ChunkColumnMeshBuffer {
    pub opaque_vertex_buffer: wgpu::Buffer,
    pub opaque_index_buffer: wgpu::Buffer,
    pub opaque_index_count: u32,
    pub opaque_vertex_count: u32,
    pub transparent_vertex_buffer: wgpu::Buffer,
    pub transparent_index_buffer: wgpu::Buffer,
    pub transparent_index_count: u32,
    pub transparent_vertex_count: u32,

    pub center: glam::Vec3,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct RenderTogglesUniform {
    pub toggles: [f32; 4], // toggles[0] = ao_strength
}

impl RenderTogglesUniform {
    pub fn new() -> Self {
        Self { toggles: [1.0, 0.0, 0.0, 0.0] }
    }

    pub fn set_ao_enabled(&mut self, enabled: bool) {
        println!("Setting ao enabled {}", enabled);
        self.toggles[0] = if enabled { 1.0 } else { 0.0 };
    }
}
