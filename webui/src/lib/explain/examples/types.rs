use std::{collections::HashMap, mem::align_of, mem::size_of, rc::Rc};

// name, size, alignment, smallest, biggest
macro_rules! number {
    ($($t:ty)*) => { $(println!("{}|{}|{}|{}|{}", stringify!($t), size_of::<$t>(), align_of::<$t>(), <$t>::MIN, <$t>::MAX);)* };
}
macro_rules! real {
    ($($t:ty)*) => { $(println!("{}|{}|{}||{:e}", stringify!($t), size_of::<$t>(), align_of::<$t>(), <$t>::MAX);)* };
}
macro_rules! other {
    ($($t:ty,)*) => { $(println!("{}|{}|{}||", stringify!($t), size_of::<$t>(), align_of::<$t>());)* };
}

fn main() {
    number!(i8 u8 i16 u16 i32 u32 i64 u64 i128 u128 isize usize);
    real!(f32 f64);
    other!(
        bool, char, (), &u8, &mut u8, *const u8, Box<u8>, Option<&u8>, Rc<u8>, fn(),
        &str, String, &[i32], Vec<i32>, [i32; 4], (u8, i32), HashMap<u8, u8>, Box<dyn Fn()>,
    );
}
