unsafe extern "C" {
    fn greet(name: &str);
}

fn main() {
    unsafe { greet("Ferris") }
}
