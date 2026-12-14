unsafe extern "C" {
    fn add(a: i32, b: i32) -> i32;
}

#[unsafe(no_mangle)]
pub fn ask() -> i32 {
    unsafe { add(1, 2) + 3 }
}
