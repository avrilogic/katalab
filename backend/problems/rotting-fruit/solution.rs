use std::collections::VecDeque;

fn minutes_to_mould(tray: Vec<Vec<i64>>) -> i64 {
    let mut g = tray;
    let rows = g.len();
    let cols = g.first().map_or(0, |r| r.len());
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut fresh = 0;
    for r in 0..rows {
        for c in 0..cols {
            match g[r][c] {
                2 => queue.push_back((r, c)),
                1 => fresh += 1,
                _ => {}
            }
        }
    }
    let mut minutes = 0;
    while !queue.is_empty() && fresh > 0 {
        minutes += 1;
        for _ in 0..queue.len() {
            let Some((r, c)) = queue.pop_front() else { break };
            for (nr, nc) in [(r + 1, c), (r.wrapping_sub(1), c), (r, c + 1), (r, c.wrapping_sub(1))] {
                if nr < rows && nc < cols && g[nr][nc] == 1 {
                    g[nr][nc] = 2;
                    fresh -= 1;
                    queue.push_back((nr, nc));
                }
            }
        }
    }
    if fresh > 0 { -1 } else { minutes }
}
