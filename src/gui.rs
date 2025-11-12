use std::fmt::format;
use std::os::raw;

use egui::epaint::Shadow;
use egui::{ Context, CursorIcon, Visuals };
use egui_wgpu::{ RendererOptions, ScreenDescriptor };
use egui_wgpu::Renderer;

use egui_winit::State;
use egui_wgpu::wgpu::{ CommandEncoder, Device, Queue, TextureFormat, TextureView };
use egui_wgpu::wgpu;
use egui_winit::winit::event::WindowEvent;
use egui_winit::winit::window::Window;

use crate::debug::{DebugData, DebugOptions};

pub fn Debug_Gui(ui: &Context, debug_options: &mut DebugOptions) {
    egui::Window
        ::new("Streamline CFD")
        // .vscroll(true)
        .default_open(true)
        .max_width(1000.0)
        .max_height(800.0)
        .default_width(800.0)
        .resizable(true)
        .anchor(egui::Align2::LEFT_TOP, [0.0, 0.0])
        .show(&ui, |mut ui| {

            for data in debug_options.get_debug_data_formatted() {
                ui.label(data);
            }
            
            /*ui.label(format!("Fps: {:?}", debug_data.fps));
            ui.label(format!("Player XYZ: {:?}", debug_data.player_pos));
            ui.label(format!("Chunks loaded: {:?}", debug_data.chunks_loaded));
            ui.label(format!("Chunks meshed: {:?}", debug_data.chunks_meshed));
            ui.label(format!("Vertex count: {:?}", debug_data.vertex_count));*/

            ui.end_row();

            if ui.add(egui::Button::new("Toggle Wireframes")).clicked() {
                debug_options.toggle_wire_frames();
            }

            ui.end_row();

            // proto_scene.egui(ui);
        });
}

pub struct EguiRenderer {
    pub context: Context,
    state: State,
    pub renderer: egui_wgpu::Renderer,
}

impl EguiRenderer {
    pub fn new(
        device: &Device,
        output_color_format: TextureFormat,
        output_depth_format: Option<TextureFormat>,
        msaa_samples: u32,
        window: &Window
    ) -> EguiRenderer {
        let egui_context = Context::default();
        let id = egui_context.viewport_id();

        const BORDER_RADIUS: f32 = 2.0;

        let visuals = Visuals {
            //window_rounding: egui::Rounding::same(BORDER_RADIUS),
            window_corner_radius: egui::CornerRadius::same(BORDER_RADIUS as u8),
            window_shadow: Shadow::NONE,
            interact_cursor: Some(CursorIcon::Grab),
            // menu_rounding: todo!(),
            ..Default::default()
        };

        egui_context.set_visuals(visuals);

        let egui_state = State::new(egui_context.clone(), id, &window, None, None, None);

        // egui_state.set_pixels_per_point(window.scale_factor() as f32);
        let render_options = RendererOptions {
            msaa_samples,
            depth_stencil_format: output_depth_format,
            dithering: false,
            predictable_texture_filtering: false,
        };
        //let renderer = egui_wgpu::Renderer::new(&device, surface_format, None, 1);
        let egui_renderer = egui_wgpu::Renderer::new(&device, output_color_format, render_options);

        EguiRenderer {
            context: egui_context,
            state: egui_state,
            renderer: egui_renderer,
        }
    }

    pub fn handle_input(&mut self, window: &Window, event: &WindowEvent) {
        let _ = self.state.on_window_event(window, event);
    }

    pub fn draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        window: &Window,
        window_surface_view: &TextureView,
        screen_descriptor: ScreenDescriptor,
        mut run_ui: impl FnMut(&Context),
    ) {
        // self.state.set_pixels_per_point(window.scale_factor() as f32);
        let raw_input = self.state.take_egui_input(&window);
        let full_output = self.context.run(raw_input, |ui| {
            run_ui(&self.context);
        });

        self.state
            .handle_platform_output(&window, full_output.platform_output);

        let tris = self
            .context
            .tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, image_delta) in &full_output.textures_delta.set {
            self.renderer
                .update_texture(&device, &queue, *id, &image_delta);
        }
        self.renderer
            .update_buffers(&device, &queue, encoder, &tris, &screen_descriptor);
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view: &window_surface_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            label: Some("egui main render pass"),
            timestamp_writes: None,
            occlusion_query_set: None,
        }).forget_lifetime();
        self.renderer.render(&mut rpass, &tris, &screen_descriptor);
        drop(rpass);
        for x in &full_output.textures_delta.free {
            self.renderer.free_texture(x)
        }
    }
}
