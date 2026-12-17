fn count_islands(chart: Vec<Vec<i64>>) -> i64 {
    let rows = chart.len();
    let cols = chart.first().map_or(0, |r| r.len());
    let mut seen = vec![vec![false; cols]; rows];
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if chart[r][c] != 1 || seen[r][c] {
                continue;
            }
            count += 1;
            seen[r][c] = true;
            let mut stack = vec![(r, c)];
            while let Some((y, x)) = stack.pop() {
                let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
                for (ny, nx) in around {
                    if ny < rows && nx < cols && chart[ny][nx] == 1 && !seen[ny][nx] {
                        seen[ny][nx] = true;
                        stack.push((ny, nx));
                    }
                }
            }
        }
    }
    count
}
