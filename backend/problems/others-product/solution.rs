fn best_bypass(gains: Vec<i64>) -> i64 {
    let n = gains.len();
    let mut left = vec![1; n];
    for i in 1..n {
        left[i] = left[i - 1] * gains[i - 1];
    }
    let (mut best, mut best_gain, mut right) = (0, 0, 1);
    for i in (0..n).rev() {
        let gain = left[i] * right;
        if i == n - 1 || gain >= best_gain {
            best = i;
            best_gain = gain;
        }
        right *= gains[i];
    }
    best as i64
}
