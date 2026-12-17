fn shortest_shift(target: i64, loads: Vec<i64>) -> i64 {
    let (mut best, mut total, mut start) = (0usize, 0i64, 0usize);
    for (end, &n) in loads.iter().enumerate() {
        total += n;
        while total >= target {
            let length = end - start + 1;
            best = if best == 0 { length } else { best.min(length) };
            total -= loads[start];
            start += 1;
        }
    }
    best as i64
}
