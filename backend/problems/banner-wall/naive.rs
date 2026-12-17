fn largest_banner(heights: Vec<i64>) -> i64 {
    let mut best = 0;
    for i in 0..heights.len() {
        let mut lowest = heights[i];
        for (j, &h) in heights.iter().enumerate().skip(i) {
            lowest = lowest.min(h);
            best = best.max(lowest * (j - i + 1) as i64);
        }
    }
    best
}
