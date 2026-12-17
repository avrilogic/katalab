fn count_endings(moves: Vec<i64>, target: i64) -> i64 {
    let total: i64 = moves.iter().sum();
    if target.abs() > total {
        return 0;
    }
    let width = (2 * total + 1) as usize;
    let mut ways = vec![0i64; width];
    ways[total as usize] = 1;
    for m in moves {
        let m = m as usize;
        let mut after = vec![0i64; width];
        for (p, &w) in ways.iter().enumerate() {
            if w == 0 {
                continue;
            }
            if p + m < width {
                after[p + m] += w;
            }
            if p >= m {
                after[p - m] += w;
            }
        }
        ways = after;
    }
    ways[(target + total) as usize]
}
