fn count_stretches(changes: Vec<i64>, gain: i64) -> i64 {
    let mut total = 0;
    for i in 0..changes.len() {
        let mut sum = 0;
        for &c in &changes[i..] {
            sum += c;
            if sum == gain {
                total += 1;
            }
        }
    }
    total
}
