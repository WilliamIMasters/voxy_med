pub mod inventory;

fn main() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
    let _ = voxy_med::run();
}