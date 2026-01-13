use std::{ collections::HashMap, sync::Arc };

use egui_wgpu::ScreenDescriptor;
use wgpu::{ Color, SurfaceTarget, SurfaceTexture, TextureView, util::DeviceExt };
use winit::window::Window;

use crate::{
    camera::{ CameraUniform, FpsCamera, Projection },
    chunk::QuadGroups,
    chunk_manager::ChunkWithNeighbours,
    debug_data::{ DebugData, DebugOptions },
    gui::{ EguiRenderer, debug_gui, hotbar_ui },
    mesher::{ self, ColumnMeshResult },
    texture,
    ui_state::UiState,
    world,
};

pub struct RenderState {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub is_surface_configured: bool,

    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,

    pub opaque_render_pipeline: wgpu::RenderPipeline,
    pub transparent_render_pipeline: wgpu::RenderPipeline,
    pub debug_pipeline: wgpu::RenderPipeline,

    pub num_indices: u32,

    pub diffuse_bind_group: wgpu::BindGroup,
    pub diffuse_texture: texture::Texture,

    pub depth_texture: texture::Texture,

    pub camera_uniform: CameraUniform,
    pub camera_buffer: wgpu::Buffer,
    pub camera_bind_group: wgpu::BindGroup,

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
        let verticies: &[Vertex] = &[];
        let vertex_buffer = device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Vertex Buffer"),
                contents: bytemuck::cast_slice(&verticies),
                usage: wgpu::BufferUsages::VERTEX,
            })
        );
        let indicies: &[u32] = &[];
        let index_buffer = device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Index Buffer"),
                contents: bytemuck::cast_slice(&indicies),
                usage: wgpu::BufferUsages::INDEX,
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

        /*let instances = (0..NUM_INSTANCES_PER_ROW)
            .flat_map(|z| {
                (0..NUM_INSTANCES_PER_ROW).map(move |x| {
                    let position =
                        cgmath::Vector3 { x: x as f32, y: 0.0, z: z as f32 } -
                        INSTANCE_DISPLACEMENT;

                    let rotation = if position.is_zero() {
                        // this is needed so an object at (0, 0, 0) won't get scaled to zero
                        // as Quaternions can affect scale if they're not created correctly
                        cgmath::Quaternion::from_axis_angle(
                            cgmath::Vector3::unit_z(),
                            cgmath::Deg(0.0)
                        )
                    } else {
                        cgmath::Quaternion::from_axis_angle(position.normalize(), cgmath::Deg(45.0))
                    };

                    Instance {
                        position,
                        rotation,
                    }
                })
            })
            .collect::<Vec<_>>();

        let instance_data = instances.iter().map(Instance::to_raw).collect::<Vec<_>>();
        let instance_buffer = device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Instance Buffer"),
                contents: bytemuck::cast_slice(&instance_data),
                usage: wgpu::BufferUsages::VERTEX,
            })
        );*/

        let depth_texture = texture::Texture::create_depth_texture(&device, &config, "depth_texture");

        let render_pipeline_layout = device.create_pipeline_layout(
            &(wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&texture_bind_group_layout, &camera_bind_group_layout],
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
        let mut opaque_desc = base_pipeline_descriptor(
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
        let num_indices = 0; // indicies.len() as u32;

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

            vertex_buffer,
            index_buffer,

            depth_texture,

            //instances,
            //instance_buffer,
            opaque_render_pipeline,
            transparent_render_pipeline,
            debug_pipeline,

            num_indices,

            diffuse_bind_group,
            diffuse_texture,

            camera_uniform,
            camera_buffer,
            camera_bind_group,

            chunk_meshes,
            //world_mesh_buffers: None,
            column_buffers: [].into(),

            gui,
        })
    }

    pub fn render(&mut self, ui_state: &mut UiState, window: &Window) -> Result<(), wgpu::SurfaceError> {
        if !self.is_surface_configured {
            return Ok(());
        }

        if self.column_buffers.is_empty() {
            return Ok(());
        }

        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(
            &(wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            })
        );

        {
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

            render_pass.set_bind_group(0, &self.diffuse_bind_group, &[]);
            render_pass.set_bind_group(1, &self.camera_bind_group, &[]);

            for (pos, column_buffer) in &self.column_buffers {
                if column_buffer.opaque_index_count > 0 {
                    render_pass.set_vertex_buffer(0, column_buffer.opaque_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        column_buffer.opaque_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32
                    );
                    render_pass.draw_indexed(0..column_buffer.opaque_index_count, 0, 0..1);
                }
            }

            if !ui_state.debug_options.show_wire_frames() {
                render_pass.set_pipeline(&self.transparent_render_pipeline);
            } else {
                render_pass.set_pipeline(&self.debug_pipeline);
            }

            for (pos, column_buffer) in &self.column_buffers {
                if column_buffer.transparent_index_count > 0 {
                    render_pass.set_vertex_buffer(0, column_buffer.transparent_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        column_buffer.transparent_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32
                    );
                    render_pass.draw_indexed(0..column_buffer.transparent_index_count, 0, 0..1);
                }
            }

            /*if let Some(world_mesh_buffers) = &self.world_mesh_buffers {
                if world_mesh_buffers.opaque_index_count > 0 {
                    render_pass.set_vertex_buffer(0, world_mesh_buffers.opaque_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        world_mesh_buffers.opaque_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32
                    );
                    render_pass.draw_indexed(0..world_mesh_buffers.opaque_index_count, 0, 0..1);
                }
                /*for (pos, mesh) in &self.chunk_meshes {
                    if mesh.opaque_index_count == 0 {
                        continue;
                    }
                    render_pass.set_vertex_buffer(0, mesh.opaque_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        mesh.opaque_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    render_pass.draw_indexed(0..mesh.opaque_index_count, 0, 0..1);
                }*/

                if !ui_state.debug_options.show_wire_frames() {
                    render_pass.set_pipeline(&self.transparent_render_pipeline);
                } else {
                    render_pass.set_pipeline(&self.debug_pipeline);
                }

                /*for (pos, mesh) in &self.chunk_meshes {
                    if mesh.transparent_index_count == 0 {
                        continue;
                    }
                    render_pass.set_vertex_buffer(0, mesh.transparent_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        mesh.transparent_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    render_pass.draw_indexed(0..mesh.transparent_index_count, 0, 0..1);
                }*/

                if world_mesh_buffers.transparent_index_count > 0 {
                    render_pass.set_vertex_buffer(0, world_mesh_buffers.transparent_vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        world_mesh_buffers.transparent_index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32
                    );
                    render_pass.draw_indexed(0..world_mesh_buffers.transparent_index_count, 0, 0..1);
                }
            }*/

            //render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            ////render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            //render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32); // 1.
            ////render_pass.draw_indexed(0..self.num_indices, 0, 0..self.instances.len() as _); // 2.
            //render_pass.draw_indexed(0..self.num_indices, 0, 0..1); // 2.
        }

        self.draw_gui(ui_state, &window, &mut encoder, &view);
        self.end_frame(encoder, output);

        Ok(())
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
        // ---- Now borrow gui mutably and DO NOT touch `self` inside closure ----
        self.gui.draw(&self.device, &self.queue, encoder, window, view, &screen_descriptor, |ctx| {
            if debug_enabled {
                debug_gui(ctx, ui_state);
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
        });
    }

    pub fn upload_chunk_mesh(&mut self, pos: (i32, i32, i32), mesh: MeshData) {
        self.chunk_meshes.insert(pos, mesh);

        //self.update_world_mesh_buffer();

        /*let opaque_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(&mesh.opaque_vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        );

        let opaque_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Index Buffer"),
                contents: bytemuck::cast_slice(&mesh.opaque_indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
        );

        let transparent_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(&mesh.transparent_vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        );

        let transparent_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Index Buffer"),
                contents: bytemuck::cast_slice(&mesh.transparent_indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
        );

        let chunk_mesh = ChunkMesh {
            opaque_vertex_buffer: opaque_vertex_buffer,
            opaque_index_buffer: opaque_index_buffer,
            opaque_index_count: mesh.opaque_indices.len() as u32,
            opaque_vertex_count: mesh.opaque_vertices.len() as u32,

            transparent_vertex_buffer: transparent_vertex_buffer,
            transparent_index_buffer: transparent_index_buffer,
            transparent_index_count: mesh.transparent_indices.len() as u32,
            transparent_vertex_count: mesh.transparent_vertices.len() as u32,
        };

        self.chunk_meshes.insert(pos, chunk_mesh);*/
    }

    /*pub fn unload_chunk_mesh(&mut self, pos: (i32, i32, i32)) {
        self.chunk_meshes.remove(&pos);

        //self.update_world_mesh_buffer();
    }*/

    /*pub fn update_world_mesh_buffer(&mut self) {
        let mut opaque_vertices = Vec::new();
        let mut opaque_indices = Vec::new();

        let mut opaque_vertex_offset = 0u32;

        for mesh in self.chunk_meshes.values() {
            // Append vertices
            opaque_vertices.extend_from_slice(&mesh.opaque_vertices);

            // Append indices with offset
            for &i in &mesh.opaque_indices {
                opaque_indices.push(i + opaque_vertex_offset);
            }

            // Move offset to next position
            opaque_vertex_offset += mesh.opaque_vertices.len() as u32;
        }

        // SAME LOGIC FOR TRANSPARENT BUFFERS
        let mut transparent_vertices = Vec::new();
        let mut transparent_indices = Vec::new();
        let mut transparent_offset = 0u32;

        for mesh in self.chunk_meshes.values() {
            transparent_vertices.extend_from_slice(&mesh.transparent_vertices);

            for &i in &mesh.transparent_indices {
                transparent_indices.push(i + transparent_offset);
            }

            transparent_offset += mesh.transparent_vertices.len() as u32;
        }

        // Now create buffers safely:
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
        self.world_mesh_buffers = Some(WorldMeshBuffers {
            opaque_vertex_buffer,
            opaque_index_buffer,
            opaque_index_count: opaque_indices.len() as u32,
            opaque_vertex_count: opaque_vertices.len() as u32,
            transparent_vertex_buffer,
            transparent_index_buffer,
            transparent_index_count: transparent_indices.len() as u32,
            transparent_vertex_count: transparent_vertices.len() as u32,
        });

        /*
        let opaque_vertexs = self
            .chunk_meshes
            .values()
            .flat_map(|m| m.opaque_vertices.clone())
            .collect::<Vec<_>>();
        let opaque_indicies = self
            .chunk_meshes
            .values()
            .flat_map(|m| m.opaque_indices.clone())
            .collect::<Vec<_>>();

        let transparent_vertexs = self
            .chunk_meshes
            .values()
            .flat_map(|m| m.transparent_vertices.clone())
            .collect::<Vec<_>>();
        let transparent_indicies = self
            .chunk_meshes
            .values()
            .flat_map(|m| m.transparent_indices.clone())
            .collect::<Vec<_>>();

        let opaque_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(&opaque_vertexs),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        );

        let opaque_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Index Buffer"),
                contents: bytemuck::cast_slice(&opaque_indicies),
                usage: wgpu::BufferUsages::INDEX,
            }),
        );

        let transparent_vertex_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(&transparent_vertexs),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        );

        let transparent_index_buffer = self.device.create_buffer_init(
            &(wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Index Buffer"),
                contents: bytemuck::cast_slice(&transparent_indicies),
                usage: wgpu::BufferUsages::INDEX,
            }),
        );

        let world_buffer = WorldMeshBuffers {
            opaque_vertex_buffer: opaque_vertex_buffer,
            opaque_index_buffer: opaque_index_buffer,
            opaque_index_count: opaque_indicies.len() as u32,
            opaque_vertex_count: opaque_vertexs.len() as u32,

            transparent_vertex_buffer: transparent_vertex_buffer,
            transparent_index_buffer: transparent_index_buffer,
            transparent_index_count: transparent_indicies.len() as u32,
            transparent_vertex_count: transparent_vertexs.len() as u32,
        };

        self.world_mesh_buffers = Some(world_buffer);

        //self.chunk_meshes.insert(pos, chunk_mesh);
        /*self.world_mesh_buffers = WorldMeshBuffers {
            opaque_vertex_buffer,
            opaque_index_buffer,
            opaque_index_count: mesh.opaque_indices.len() as u32,
            opaque_vertex_count: mesh.opaque_vertices.len() as u32,

            transparent_vertex_buffer,
            transparent_index_buffer,
            transparent_index_count: mesh.transparent_indices.len() as u32,
            transparent_vertex_count: mesh.transparent_vertices.len() as u32,
        };*/

        */
    }*/

    pub fn get_meshed_chunks_count(&self) -> usize {
        self.chunk_meshes.len()
    }
    pub fn get_vertex_count(&self) -> usize {
        let x: u32 = self.column_buffers.iter().map(|b| b.1.opaque_index_count + b.1.transparent_index_count).sum();
        return x as usize;
        /*if let Some(world_mesh_buffer) = &self.world_mesh_buffers {
            return (world_mesh_buffer.opaque_vertex_count + world_mesh_buffer.transparent_vertex_count)
                .try_into()
                .unwrap();
        } else {
            return 0;
        }*/
    }
}

fn base_pipeline_descriptor<'a>(
    label: &'a str,
    layout: &'a wgpu::PipelineLayout,
    shader: &'a wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    vertex_buffers: &'a [wgpu::VertexBufferLayout<'a>],
    targets: &'a [Option<wgpu::ColorTargetState>]
) -> wgpu::RenderPipelineDescriptor<'a> {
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

pub struct ChunkColumnMeshBuffer {
    pub opaque_vertex_buffer: wgpu::Buffer,
    pub opaque_index_buffer: wgpu::Buffer,
    pub opaque_index_count: u32,
    pub opaque_vertex_count: u32,

    pub transparent_vertex_buffer: wgpu::Buffer,
    pub transparent_index_buffer: wgpu::Buffer,
    pub transparent_index_count: u32,
    pub transparent_vertex_count: u32,
}

pub struct WorldMeshBuffers {
    pub opaque_vertex_buffer: wgpu::Buffer,
    pub opaque_index_buffer: wgpu::Buffer,
    pub opaque_index_count: u32,
    pub opaque_vertex_count: u32,

    pub transparent_vertex_buffer: wgpu::Buffer,
    pub transparent_index_buffer: wgpu::Buffer,
    pub transparent_index_count: u32,
    pub transparent_vertex_count: u32,
}
pub struct ChunkMesh {
    pub opaque_vertex_buffer: wgpu::Buffer,
    pub opaque_index_buffer: wgpu::Buffer,
    pub opaque_index_count: u32,
    pub opaque_vertex_count: u32,

    pub transparent_vertex_buffer: wgpu::Buffer,
    pub transparent_index_buffer: wgpu::Buffer,
    pub transparent_index_count: u32,
    pub transparent_vertex_count: u32,
}
