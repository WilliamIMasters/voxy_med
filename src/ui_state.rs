use crate::{debug_data::DebugOptions, world::{DebugInv}};



pub struct UiState{
   pub debug_enabled: bool,
   pub debug_options: DebugOptions,

   pub debug_inv: Option<DebugInv>,
}

impl UiState {
   pub fn new() -> Self {
      Self { debug_enabled: false, debug_options: DebugOptions::default(), debug_inv: None }
   }
}