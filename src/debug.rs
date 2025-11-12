use std::{ collections::HashMap, iter::{ self, Map }, panic::set_hook, vec };

use glam::Vec3;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

pub struct DebugOptions {
    pub debug_enabled: bool,
    show_wire_frames: bool,

    debug_data: HashMap<DebugData, String>,
}

impl DebugOptions {
    pub fn default() -> Self {
        Self { debug_enabled: false, show_wire_frames: false, debug_data: HashMap::default() }
    }

    pub fn show_wire_frames(&self) -> bool {
        self.show_wire_frames
    }

    pub fn toggle_wire_frames(&mut self) {
        self.show_wire_frames = !self.show_wire_frames;
    }

    pub fn update_data(&mut self, key: DebugData, data: String) {
        self.debug_data.insert(key, data);
    }

    pub fn get_debug_data_formatted(&self) -> impl Iterator<Item = String> {
        //self.debug_data.iter().map(|kv| format!("{:?}: {:?}", kv.0, kv.1))
        /*for dd in DebugData::iter() {
         if let data= self.debug_data.get(&dd) {
            return format!("{:?}: {:?}", dd, data);
         }
      }*/
        DebugData::iter().map(|dd| {
            if let Some(data) = self.debug_data.get(&dd) {
                return format!("{:?}: {:?}", dd, data);
            }
            return format!("{:?}: ", dd);
        })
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
       self.to_array().map(|f| format!("{:.2}",f)).join(", ")
   }
}