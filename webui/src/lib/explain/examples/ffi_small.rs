#[repr(C)]
pub struct Point {
    x: i32,
    y: i32,
}

#[unsafe(no_mangle)]
pub extern "C" fn sum(p: Point) -> i32 {
    p.x.wrapping_add(p.y)
}
