#[derive(Clone, Debug)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rot_x: f32,
    pub rot_y: f32,
    pub rot_z: f32,
    pub scale: f32,
}
impl Transform {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            x,
            y,
            z,
            rot_x: 0.0,
            rot_y: 0.0,
            rot_z: 0.0,
            scale: 1.0,
        }
    }

    pub fn get_position_vec3(&self) -> glam::Vec3 {
        glam::Vec3::new(self.x, self.y, self.z)
    }

    pub fn to_debug_string(&self) -> String {
        format!("Pos: ({:.2}, {:.2}, {:.2}) Rot: ({:.2}, {:.2}, {:.2}) Scale: {:.2}",
            self.x, self.y, self.z,
            self.rot_x, self.rot_y, self.rot_z,
            self.scale)
    }
}

#[derive(Clone, Debug)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Velocity {
    pub fn new() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerTag;