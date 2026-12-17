fn smallest_load(crates: Vec<i64>, days: i64) -> i64 {
    let mut limit = crates.iter().copied().max().unwrap_or(0);
    loop {
        let (mut count, mut load) = (1, 0);
        for &w in &crates {
            if load + w > limit {
                count += 1;
                load = 0;
            }
            load += w;
        }
        if count <= days {
            return limit;
        }
        limit += 1;
    }
}
