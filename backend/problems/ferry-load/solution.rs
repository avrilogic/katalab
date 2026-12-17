fn days_needed(crates: &[i64], limit: i64) -> i64 {
    let (mut count, mut load) = (1, 0);
    for &w in crates {
        if load + w > limit {
            count += 1;
            load = 0;
        }
        load += w;
    }
    count
}

fn smallest_load(crates: Vec<i64>, days: i64) -> i64 {
    let mut lo = crates.iter().copied().max().unwrap_or(0);
    let mut hi: i64 = crates.iter().sum();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if days_needed(&crates, mid) <= days {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}
