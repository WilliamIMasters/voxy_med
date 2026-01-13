use std::time::{Duration, Instant};

pub struct ScopedTimer {
    label: &'static str,
    start: Instant,
}
impl ScopedTimer {
    pub fn new(label: &'static str) -> Self {
        Self { label, start: Instant::now() }
    }
}
impl Drop for ScopedTimer {
    fn drop(&mut self) {
        let ms = self.start.elapsed().as_secs_f64() * 1000.0;
        // Replace with log::info! if you prefer
        println!("[TIMING] {:<30} {:>8.3}ms", self.label, ms);
    }
}

#[macro_export]
macro_rules! time_scope {
    ($label:expr) => {
        let _t = debug::timing::ScopedTimer::new($label);
    };
}
