use std::ops::RangeInclusive;

use egui::epaint::Shadow;
use egui::{ Color32, Context, CursorIcon, Id, Rect, Sense, Stroke, Visuals, pos2 };
use egui_wgpu::{ RendererOptions, ScreenDescriptor };

use egui_winit::State;
use egui_wgpu::wgpu::{ CommandEncoder, Device, Queue, TextureFormat, TextureView };
use egui_wgpu::wgpu;
use egui_winit::winit::event::WindowEvent;
use egui_winit::winit::window::Window;

use crate::ui_state::UiState;

pub fn hotbar_ui(ctx: &Context, atlas_id: egui::TextureId, ui_state: &UiState) {
    // egui::Window

    if let Some(debug_inv) = &ui_state.debug_inv {
        egui::Area
            ::new(Id::new("HotBar"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_black_alpha(120))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for i in 0..10 {
                                let (rect, _resp) = ui.allocate_exact_size(egui::Vec2::splat(40.0), Sense::empty());

                                let bg = Color32::from_black_alpha(80);
                                ui.painter().rect_filled(rect, 4.0, bg);

                                let stroke = if i == debug_inv.selected_index /*hotbar.selected*/ {
                                    Stroke::new(2.0, Color32::YELLOW)
                                } else {
                                    Stroke::new(1.0, Color32::GRAY)
                                };
                                ui.painter().rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);

                                if let Some(block) = debug_inv.blocks[i as usize] {
                                    //let color = block_debug_color(block);
                                    //ui.painter().circle_filled(rect.center(), 10.0, color);
                                    let face_coords = block
                                        .get_block_data()
                                        .unwrap()
                                        .get_face_tex_coords(&crate::chunk::Axis::Y, &true);
                                    let uv = [
                                        face_coords[0][0],
                                        face_coords[0][1],
                                        face_coords[3][0],
                                        face_coords[3][1],
                                    ];

                                    paint_sprite_in_rect(ui, rect, atlas_id, uv);
                                    //hotbar_slot_sprite(ui, atlas_id, uv);
                                }
                            }
                        });
                    });
            });
    }
}

pub fn debug_gui<F: FnMut(bool)>(
    ui: &Context,
    ui_state: &mut UiState,
    set_ao_enabled: &mut F,
) {
    egui::Window
        ::new("Debug Options")
        // .vscroll(true)
        .collapsible(false)
        .default_open(true)
        .max_width(1000.0)
        .max_height(800.0)
        .default_width(800.0)
        .resizable(true)
        .anchor(egui::Align2::LEFT_TOP, [0.0, 0.0])
        .show(&ui, |ui| {
            for data in ui_state.debug_options.get_debug_data_formatted() {
                ui.label(data);
            }

            ui.end_row();

            ui.add(
                egui::Checkbox::new(&mut ui_state.debug_options.feature_toggles.show_wire_frames, "Toggle Wireframes")
            );
            if ui.add(egui::Checkbox::new(&mut ui_state.debug_options.feature_toggles.use_ao, "use ao")).clicked() {
                println!("toggle ao clicked!");
                set_ao_enabled(ui_state.debug_options.feature_toggles.use_ao);
            }
            if ui.add(egui::Checkbox::new(&mut ui_state.debug_options.feature_toggles.render_transparent_blocks, "Render Transparent Blocks")).clicked() {
                println!("toggle transparent blocks clicked! {:?}", ui_state.debug_options.feature_toggles.render_transparent_blocks);
                //set_ao_enabled(ui_state.debug_options.feature_toggles.use_ao);
            }
            let render_radius = &mut ui_state.debug_options.render_radius;
            ui.add(egui::Slider::new( render_radius, RangeInclusive::new(1, 64)));
            //println!("renderRadius: {}", render_radius);
            ui.end_row();
        });
}

pub fn paint_sprite_in_rect(
    ui: &egui::Ui,
    rect: Rect,
    atlas_id: egui::TextureId,
    uv: [f32; 4] // [u0, v0, u1, v1] in 0..1
) {
    let [u0, v0, u1, v1] = uv;

    // Optional padding so it doesn't touch border
    let img_rect = rect.shrink(4.0);

    // Build a textured quad mesh
    let mut mesh = egui::Mesh::with_texture(atlas_id);

    let min = img_rect.min;
    let max = img_rect.max;

    // Note: egui UV origin is top-left in normalized coordinates for egui textures.
    // If yours is upside down, swap v0/v1 (see note below).
    mesh.vertices.push(egui::epaint::Vertex {
        pos: pos2(min.x, min.y),
        uv: pos2(u0, v0),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: pos2(max.x, min.y),
        uv: pos2(u1, v0),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: pos2(max.x, max.y),
        uv: pos2(u1, v1),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: pos2(min.x, max.y),
        uv: pos2(u0, v1),
        color: Color32::WHITE,
    });

    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);

    ui.painter().add(egui::Shape::mesh(mesh));
}

pub struct EguiRenderer {
    pub context: Context,
    state: State,
    pub renderer: egui_wgpu::Renderer,
    pub atlas_id: egui::TextureId,
}

impl EguiRenderer {
    pub fn new(
        device: &Device,
        output_color_format: TextureFormat,
        output_depth_format: Option<TextureFormat>,
        msaa_samples: u32,
        window: &Window,
        atlas_view: &wgpu::TextureView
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
        let mut egui_renderer = egui_wgpu::Renderer::new(&device, output_color_format, render_options);

        let atlas_id = egui_renderer.register_native_texture(device, atlas_view, wgpu::FilterMode::Nearest);

        EguiRenderer {
            context: egui_context,
            state: egui_state,
            renderer: egui_renderer,
            atlas_id,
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
        screen_descriptor: &ScreenDescriptor,
        mut run_ui: impl FnMut(&Context)
    ) {
        // self.state.set_pixels_per_point(window.scale_factor() as f32);
        let raw_input = self.state.take_egui_input(&window);
        let full_output = self.context.run(raw_input, |_ui| {
            run_ui(&self.context);
        });

        self.state.handle_platform_output(&window, full_output.platform_output);

        let tris = self.context.tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, image_delta) in &full_output.textures_delta.set {
            self.renderer.update_texture(&device, &queue, *id, &image_delta);
        }
        self.renderer.update_buffers(&device, &queue, encoder, &tris, screen_descriptor);
        let mut rpass = encoder
            .begin_render_pass(
                &(wgpu::RenderPassDescriptor {
                    color_attachments: &[
                        Some(wgpu::RenderPassColorAttachment {
                            depth_slice: None,
                            view: &window_surface_view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        }),
                    ],
                    depth_stencil_attachment: None,
                    label: Some("egui main render pass"),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
            )
            .forget_lifetime();
        self.renderer.render(&mut rpass, &tris, &screen_descriptor);
        drop(rpass);
        for x in &full_output.textures_delta.free {
            self.renderer.free_texture(x);
        }
    }
}
