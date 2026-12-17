fn fewest_rafts(weights: Vec<i64>, limit: i64) -> i64 {
    let mut w = weights;
    w.sort_unstable();
    let (mut lo, mut hi, mut rafts) = (0, w.len(), 0);
    while lo < hi {
        if lo + 1 < hi && w[lo] + w[hi - 1] <= limit {
            lo += 1;
        }
        hi -= 1;
        rafts += 1;
    }
    rafts
}
