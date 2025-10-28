use std::time::{Duration, Instant};

pub struct FpsCounter {
    frame_count: u32,
    fps_timer: Instant,
    fps: f32,
}

impl FpsCounter {
    pub fn new() -> Self {
        Self {
            frame_count: 0,
            fps_timer: Instant::now(),
            fps: 0.0,
        }
    }
    

    pub fn update(&mut self) {
        self.frame_count += 1;
        let elapsed = self.fps_timer.elapsed();
        if elapsed >= Duration::from_secs(1) {
            self.fps = self.frame_count as f32 / elapsed.as_secs_f32();
            self.frame_count = 0;
            self.fps_timer = Instant::now();
        }
    }

    /// Returns the current FPS value.
    pub fn current_fps(&self) -> f32 {
        self.fps
    }

    /// Returns true once per second to indicate the window title can be updated.
    pub fn should_update_window_title(&self) -> bool {
        self.frame_count == 0
    }
}