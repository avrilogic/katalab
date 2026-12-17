fn kth_fastest(first: Vec<i64>, second: Vec<i64>, k: i64) -> i64 {
    let k = usize::try_from(k).unwrap_or(1);
    let (mut lo, mut hi) = (k.saturating_sub(second.len()), k.min(first.len()));
    while lo < hi {
        let i = lo + (hi - lo) / 2;
        if first[i] < second[k - i - 1] {
            lo = i + 1;
        } else {
            hi = i;
        }
    }
    let (i, j) = (lo, k - lo);
    match (i, j) {
        (0, _) => second[j - 1],
        (_, 0) => first[i - 1],
        _ => first[i - 1].max(second[j - 1]),
    }
}
