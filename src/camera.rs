use std::{ f32::consts::FRAC_PI_2, time::Duration };

use cgmath::{ InnerSpace, Matrix4, Point3, Rad, Vector3, perspective };
use glam::Vec3;
use winit::{ event::ElementState, keyboard::KeyCode };

pub struct Camera {
    pub eye: cgmath::Point3<f32>,
    pub target: cgmath::Point3<f32>,
    pub up: cgmath::Vector3<f32>,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}
#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);
const SAFE_FRAC_PI_2: f32 = FRAC_PI_2 - 0.0001;

impl Camera {
    fn build_view_projection_matrix(&self) -> cgmath::Matrix4<f32> {
        let view = cgmath::Matrix4::look_at_rh(self.eye, self.target, self.up);
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, self.znear, self.zfar);

        return OPENGL_TO_WGPU_MATRIX * proj * view;
    }
}

#[derive(Debug)]
pub struct FpsCamera {
    pub position: Vec3,
    pub yaw: Rad<f32>,
    pub pitch: Rad<f32>,
}

impl FpsCamera {
    pub fn new<V: Into<Vec3>, Y: Into<Rad<f32>>, P: Into<Rad<f32>>>(position: V, yaw: Y, pitch: P) -> Self {
        Self {
            position: position.into(),
            yaw: yaw.into(),
            pitch: pitch.into(),
        }
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();
        Vec3::new(cos_pitch * sin_yaw, sin_pitch, -cos_pitch * cos_yaw).normalize()
    }

    // Returns the right direction vector (+X when yaw = 0)
    pub fn right(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();
        Vec3::new(cos_yaw, 0.0, sin_yaw).normalize()
    }

    // Returns the up vector (always +Y in this case, since we’re not rolling)
    pub fn up(&self) -> Vec3 {
        Vec3::Y
    }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        let pos = Point3::new(self.position.x, self.position.y, self.position.z);
        Matrix4::look_to_rh(
            pos,
            Vector3::new(cos_pitch * sin_yaw, sin_pitch, -cos_pitch * cos_yaw).normalize(),
            Vector3::unit_y()
        )
    }

    /*pub fn forward(&self) -> Vec3 {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();
        Vec3::new(cos_pitch * sin_yaw, sin_pitch, -cos_pitch * cos_yaw).normalize()
    }
    // pub fn forward(&self) -> Vec3 {
    //     let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
    //     let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();
    //     Vec3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize()
    // }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        Matrix4::look_to_rh(
            self.position,
            Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize(),
            Vector3::unit_y()
        )
    }*/
}
pub struct Projection {
    aspect: f32,
    fovy: Rad<f32>,
    znear: f32,
    zfar: f32,
}

impl Projection {
    pub fn new<F: Into<Rad<f32>>>(width: u32, height: u32, fovy: F, znear: f32, zfar: f32) -> Self {
        Self {
            aspect: (width as f32) / (height as f32),
            fovy: fovy.into(),
            znear,
            zfar,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = (width as f32) / (height as f32);
    }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        OPENGL_TO_WGPU_MATRIX * perspective(self.fovy, self.aspect, self.znear, self.zfar)
    }
}
#[derive(Debug)]
pub struct FpsCameraController {
    amount_left: f32,
    amount_right: f32,
    amount_forward: f32,
    amount_backward: f32,
    amount_up: f32,
    amount_down: f32,
    rotate_horizontal: f32,
    rotate_vertical: f32,
    scroll: f32,
    speed: f32,
    sprint_speed: f32,
    sensitivity: f32,
    is_sprinting: bool,
}

impl FpsCameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            amount_left: 0.0,
            amount_right: 0.0,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_up: 0.0,
            amount_down: 0.0,
            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            scroll: 0.0,
            speed,
            sprint_speed: speed * 2.0,
            sensitivity,
            is_sprinting: false,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode, is_pressed: bool) -> bool {
        let amount = if is_pressed { 1.0 } else { 0.0 };
        match key {
            KeyCode::KeyW => {
                self.amount_forward = amount;
                true
            }
            KeyCode::KeyS => {
                self.amount_backward = amount;
                true
            }
            KeyCode::KeyA => {
                self.amount_left = amount;
                true
            }
            KeyCode::KeyD => {
                self.amount_right = amount;
                true
            }
            KeyCode::Space => {
                self.amount_up = amount;
                true
            }
            KeyCode::ControlLeft => {
                self.amount_down = amount;
                true
            }
            KeyCode::ShiftLeft => {
                self.is_sprinting = is_pressed;
                true
            }
            _ => false,
        }
    }

    pub fn handle_mouse_movement(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = mouse_dy as f32;
    }

    /*pub fn handle_mouse_scroll(&mut self, delta: &MouseScrollDelta) {
        self.scroll = -match delta {
            // I'm assuming a line is about 100 pixels
            MouseScrollDelta::LineDelta(_, scroll) => scroll * 100.0,
            MouseScrollDelta::PixelDelta(PhysicalPosition {
                y: scroll,
                ..
            }) => *scroll as f32,
        };
    }*/

    pub fn update_camera(&mut self, camera: &mut FpsCamera, dt: Duration) {
    let dt = dt.as_secs_f32();
    let speed = if self.is_sprinting { self.sprint_speed } else { self.speed };

    // Movement directions
    let forward = camera.forward();
    let right = camera.right();
    let up = camera.up();

    // Movement
    camera.position += forward * (self.amount_forward - self.amount_backward) * speed * dt;
    camera.position += right * (self.amount_right - self.amount_left) * speed * dt;
    camera.position += up * (self.amount_up - self.amount_down) * speed * dt;

    // Scroll movement (optional zoom/fly)
    camera.position += forward * self.scroll * speed * self.sensitivity * dt;
    self.scroll = 0.0;

    // Rotation
    camera.yaw += Rad(self.rotate_horizontal) * self.sensitivity * dt;
    camera.pitch += Rad(-self.rotate_vertical) * self.sensitivity * dt;

    self.rotate_horizontal = 0.0;
    self.rotate_vertical = 0.0;

    // Clamp pitch
    camera.pitch.0 = camera.pitch.0.clamp(-SAFE_FRAC_PI_2, SAFE_FRAC_PI_2);
}
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_position: [f32; 4],
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        use cgmath::SquareMatrix;
        Self {
            view_proj: cgmath::Matrix4::identity().into(),
            view_position: [0.0; 4],
        }
    }

    pub fn update_view_proj(&mut self, camera: &FpsCamera, projection: &Projection) {
        let cam_pos = Point3::new(camera.position.x,camera.position.y,camera.position.z);
        self.view_position = cam_pos.to_homogeneous().into();
        self.view_proj = (projection.calc_matrix() * camera.calc_matrix()).into();
    }
}
