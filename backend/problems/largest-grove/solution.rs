fn largest_grove(survey: Vec<Vec<i64>>) -> i64 {
    let rows = survey.len();
    let cols = survey.first().map_or(0, |r| r.len());
    let mut seen = vec![vec![false; cols]; rows];
    let mut best = 0;
    for r in 0..rows {
        for c in 0..cols {
            if survey[r][c] != 1 || seen[r][c] {
                continue;
            }
            seen[r][c] = true;
            let mut stack = vec![(r, c)];
            let mut size = 0;
            while let Some((y, x)) = stack.pop() {
                size += 1;
                let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
                for (ny, nx) in around {
                    if ny < rows && nx < cols && survey[ny][nx] == 1 && !seen[ny][nx] {
                        seen[ny][nx] = true;
                        stack.push((ny, nx));
                    }
                }
            }
            best = best.max(size);
        }
    }
    best
}
