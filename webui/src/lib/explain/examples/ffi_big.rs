#[repr(C)]
pub struct Quad {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn total(q: Quad) -> f64 {
    q.a + q.b + q.c + q.d
}
