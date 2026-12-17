fn tick(digits: Vec<i64>) -> Vec<i64> {
    let mut out = digits;
    for d in out.iter_mut().rev() {
        if *d < 9 {
            *d += 1;
            return out;
        }
        *d = 0;
    }
    out.insert(0, 1);
    out
}
