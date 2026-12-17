fn largest_banner(heights: Vec<i64>) -> i64 {
    let mut stack: Vec<usize> = Vec::new();
    let mut best = 0;
    for i in 0..=heights.len() {
        let h = heights.get(i).copied().unwrap_or(0);
        while let Some(&top) = stack.last() {
            if heights[top] < h {
                break;
            }
            stack.pop();
            let left = stack.last().map_or(0, |&l| l + 1);
            best = best.max(heights[top] * (i - left) as i64);
        }
        stack.push(i);
    }
    best
}
