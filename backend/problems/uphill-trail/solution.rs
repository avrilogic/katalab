fn longest_trail(heights: Vec<Vec<i64>>) -> i64 {
    let rows = heights.len();
    let cols = heights.first().map_or(0, |r| r.len());
    let mut order: Vec<(usize, usize)> = (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))).collect();
    order.sort_unstable_by_key(|&(r, c)| std::cmp::Reverse(heights[r][c]));
    let mut up = vec![vec![1i64; cols]; rows];
    let mut best = 0;
    for (r, c) in order {
        let around = [(r + 1, c), (r.wrapping_sub(1), c), (r, c + 1), (r, c.wrapping_sub(1))];
        for (y, x) in around {
            if y < rows && x < cols && heights[y][x] > heights[r][c] {
                up[r][c] = up[r][c].max(up[y][x] + 1);
            }
        }
        best = best.max(up[r][c]);
    }
    best
}
