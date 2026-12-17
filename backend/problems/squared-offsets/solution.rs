fn sorted_squares(offsets: Vec<i64>) -> Vec<i64> {
    let mut out = vec![0; offsets.len()];
    let (mut lo, mut hi) = (0, offsets.len());
    for at in (0..out.len()).rev() {
        let (a, b) = (offsets[lo] * offsets[lo], offsets[hi - 1] * offsets[hi - 1]);
        if a > b {
            out[at] = a;
            lo += 1;
        } else {
            out[at] = b;
            hi -= 1;
        }
    }
    out
}
