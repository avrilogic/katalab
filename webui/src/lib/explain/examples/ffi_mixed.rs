#[unsafe(no_mangle)]
pub extern "C" fn scale(x: f64, n: i32) -> f64 {
    x * n as f64
}
