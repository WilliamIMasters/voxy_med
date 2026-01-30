use std::{ collections::HashMap };

use glam::Vec3;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

pub struct DebugOptions {
    pub feature_toggles: FeatureToggles,
    debug_data: HashMap<DebugData, String>,
    pub render_radius: i32,
}

impl DebugOptions {
    pub fn default() -> Self {
        Self { feature_toggles: FeatureToggles::new(), debug_data: HashMap::default() , render_radius: 8}
    }

    pub fn show_wire_frames(&self) -> bool {
        self.feature_toggles.show_wire_frames
    }

    pub fn update_data(&mut self, key: DebugData, data: String) {
        self.debug_data.insert(key, data);
    }

    pub fn get_debug_data_formatted(&self) -> impl Iterator<Item = String> {
        DebugData::iter().map(|dd| {
            if let Some(data) = self.debug_data.get(&dd) {
                return format!("{:?}: {:?}", dd, data);
            }
            return format!("{:?}: ", dd);
        })
    }
}

pub struct FeatureToggles {
    pub show_wire_frames: bool,

    pub use_ao: bool,

    pub render_transparent_blocks: bool
}
impl FeatureToggles {
    pub fn new() -> Self {
        FeatureToggles { show_wire_frames: false, use_ao: true, render_transparent_blocks: true  }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, EnumIter)]
pub enum DebugData {
    Fps,
    PlayerPos,

    VertexCount,

    LoadedChunks,
    MeshedChunks,
}

pub trait ToDebugString {
    fn to_debug_string(&self) -> String;
}
impl ToDebugString for f32 {
    fn to_debug_string(&self) -> String {
        format!("{:.2}", self)
    }
}
impl ToDebugString for Vec3 {
    fn to_debug_string(&self) -> String {
        self.to_array()
            .map(|f| format!("{:.2}", f))
            .join(", ")
    }
}
