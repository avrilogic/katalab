fn inner_islets(photo: Vec<Vec<i64>>) -> i64 {
    let rows = photo.len();
    let cols = photo.first().map_or(0, |r| r.len());
    let mut seen = vec![vec![false; cols]; rows];
    let fill = |seen: &mut Vec<Vec<bool>>, r: usize, c: usize| {
        seen[r][c] = true;
        let mut stack = vec![(r, c)];
        while let Some((y, x)) = stack.pop() {
            let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
            for (ny, nx) in around {
                if ny < rows && nx < cols && photo[ny][nx] == 1 && !seen[ny][nx] {
                    seen[ny][nx] = true;
                    stack.push((ny, nx));
                }
            }
        }
    };
    for r in 0..rows {
        for c in 0..cols {
            let on_edge = r == 0 || r == rows - 1 || c == 0 || c == cols - 1;
            if on_edge && photo[r][c] == 1 && !seen[r][c] {
                fill(&mut seen, r, c);
            }
        }
    }
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if photo[r][c] == 1 && !seen[r][c] {
                count += 1;
                fill(&mut seen, r, c);
            }
        }
    }
    count
}
