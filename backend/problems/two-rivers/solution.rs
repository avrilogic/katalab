fn both_rivers(heights: Vec<Vec<i64>>) -> i64 {
    let rows = heights.len();
    let cols = heights.first().map_or(0, |r| r.len());
    let reach = |starts: Vec<(usize, usize)>| {
        let mut seen = vec![vec![false; cols]; rows];
        let mut stack = Vec::new();
        for (r, c) in starts {
            if !seen[r][c] {
                seen[r][c] = true;
                stack.push((r, c));
            }
        }
        while let Some((y, x)) = stack.pop() {
            let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
            for (ny, nx) in around {
                if ny < rows && nx < cols && !seen[ny][nx] && heights[ny][nx] >= heights[y][x] {
                    seen[ny][nx] = true;
                    stack.push((ny, nx));
                }
            }
        }
        seen
    };
    if rows == 0 || cols == 0 {
        return 0;
    }
    let wend = reach((0..cols).map(|c| (0, c)).chain((0..rows).map(|r| (r, 0))).collect());
    let ost = reach((0..cols).map(|c| (rows - 1, c)).chain((0..rows).map(|r| (r, cols - 1))).collect());
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if wend[r][c] && ost[r][c] {
                count += 1;
            }
        }
    }
    count
}
