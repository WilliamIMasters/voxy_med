use glam::{IVec3, Vec3};

use crate::{block::Block, chunk::{Axis, Side}};

pub fn raycast<T: Fn(IVec3) -> Option<Block>>(origin: Vec3, direction: Vec3, reach_distance: u8, get_block: T) -> Option<(IVec3, Side)> {
   
    let dir = direction.normalize();

    // Start voxel and DDA setup
    let mut pos = origin.floor().as_ivec3();
    let step = dir.signum();
    let t_delta = (step / dir).abs();
    let mut t_max = ((pos.as_vec3() + step.max(Vec3::ZERO) - origin) / dir).abs();

    let mut last_side = Side { axis: Axis::X, positive: true }; // placeholder

    for _ in 0..reach_distance + 1 {
        // Check the current voxel
        if let Some(block) = get_block(pos) {
            if block.is_solid() {
                return Some((pos, last_side));
            }
        }

        // Step through voxel grid
        if t_max.x < t_max.y && t_max.x < t_max.z {
            pos.x += step.x as i32;
            last_side = Side { axis: Axis::X, positive: step.x < 0.0 };
            t_max.x += t_delta.x;
        } else if t_max.y < t_max.z {
            pos.y += step.y as i32;
            last_side = Side { axis: Axis::Y, positive: step.y < 0.0 };
            t_max.y += t_delta.y;
        } else {
            pos.z += step.z as i32;
            last_side = Side { axis: Axis::Z, positive: step.z < 0.0 };
            t_max.z += t_delta.z;
        }
    }

    None
}
