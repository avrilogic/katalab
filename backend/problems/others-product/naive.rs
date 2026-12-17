fn best_bypass(gains: Vec<i64>) -> i64 {
    let (mut best, mut best_gain) = (0, 0);
    for i in 0..gains.len() {
        let mut gain = 1;
        for (j, &g) in gains.iter().enumerate() {
            if j != i {
                gain *= g;
            }
        }
        if i == 0 || gain > best_gain {
            best = i;
            best_gain = gain;
        }
    }
    best as i64
}
