#[allow(dead_code)]
struct Reading {
    kind: u8,
    value: f64,
    flag: u8,
    count: i32,
}

#[allow(dead_code)]
#[repr(C)]
struct LikeC {
    kind: u8,
    value: f64,
    flag: u8,
    count: i32,
}

fn main() {
    println!("Reading: {} bytes", size_of::<Reading>());
    println!("LikeC: {} bytes", size_of::<LikeC>());
}
