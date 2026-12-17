fn longest_rise(points: Vec<i64>) -> i64 {
    let mut best = vec![1i64; points.len()];
    for i in 0..points.len() {
        for j in 0..i {
            if points[j] < points[i] && best[j] + 1 > best[i] {
                best[i] = best[j] + 1;
            }
        }
    }
    best.into_iter().max().unwrap_or(0)
}
