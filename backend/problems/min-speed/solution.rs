fn slowest_pace(piles: Vec<i64>, hours: i64) -> i64 {
    let (mut lo, mut hi) = (1, piles.iter().copied().max().unwrap_or(1));
    while lo < hi {
        let k = lo + (hi - lo) / 2;
        let needed: i64 = piles.iter().map(|p| (p + k - 1) / k).sum();
        if needed <= hours {
            hi = k;
        } else {
            lo = k + 1;
        }
    }
    lo
}
