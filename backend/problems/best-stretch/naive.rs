fn best_stretch(changes: Vec<i64>) -> i64 {
    let mut best = changes[0];
    for i in 0..changes.len() {
        let mut total = 0;
        for &c in &changes[i..] {
            total += c;
            best = best.max(total);
        }
    }
    best
}
