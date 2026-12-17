fn fewest_stickers(points: Vec<i64>) -> i64 {
    let n = points.len();
    let mut give = vec![1i64; n];
    for i in 1..n {
        if points[i] > points[i - 1] {
            give[i] = give[i - 1] + 1;
        }
    }
    for i in (0..n.saturating_sub(1)).rev() {
        if points[i] > points[i + 1] {
            give[i] = give[i].max(give[i + 1] + 1);
        }
    }
    give.iter().sum()
}
