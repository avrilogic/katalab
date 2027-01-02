//! The texts lie beside the crates, where Cargo does not look for changes.

fn main() {
    for dir in ["exercises", "problems", "asm", "design"] {
        println!("cargo:rerun-if-changed=../../{dir}");
    }
}
