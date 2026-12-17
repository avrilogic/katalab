fn best_stretch(changes: Vec<i64>) -> i64 {
    let mut best = changes[0];
    let mut cur = changes[0];
    for &v in &changes[1..] {
        cur = v.max(cur + v);
        best = best.max(cur);
    }
    best
}
