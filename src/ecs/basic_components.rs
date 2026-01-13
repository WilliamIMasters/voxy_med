use glam::{Vec2, Vec3};

#[derive(Clone, Debug)]#[allow(dead_code)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec2, // pitch, yaw
    pub scale: f32,
}
#[allow(dead_code)]
impl Transform {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: Vec3::new(x, y, z),
            rotation: Vec2::ZERO,
            scale: 1.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        let yaw = self.rotation.x;
        let pitch = self.rotation.y;
        Vec3::new(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize()
    }

    pub fn right(&self) -> Vec3 {
        let yaw = self.rotation.x + std::f32::consts::FRAC_PI_2;
        Vec3::new(yaw.cos(), 0.0, yaw.sin()).normalize()
    }

    pub fn to_debug_string(&self) -> String {
        format!("Pos: ({:.2}, {:.2}, {:.2}) Rot: ({:.2}, {:.2}) Scale: {:.2}",
            self.position.x, self.position.y, self.position.z,
            self.rotation.x, self.rotation.y,
            self.scale)
    }
}

#[derive(Clone, Debug)]
pub struct Velocity{
    pub value: Vec3,
}
impl Velocity {
    pub fn new() -> Self {
        Self { value: Vec3::ZERO }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerTag;