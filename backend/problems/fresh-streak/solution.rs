fn longest_fresh(log: String) -> i64 {
    let mut last = [usize::MAX; 128];
    let (mut best, mut start) = (0, 0);
    for (i, &c) in log.as_bytes().iter().enumerate() {
        let seen = last[usize::from(c & 127)];
        if seen != usize::MAX && seen >= start {
            start = seen + 1;
        }
        last[usize::from(c & 127)] = i;
        best = best.max(i - start + 1);
    }
    best as i64
}
