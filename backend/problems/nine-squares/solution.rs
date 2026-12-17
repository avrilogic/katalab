struct Puzzle {
    g: Vec<Vec<i64>>,
    rows: [u32; 9],
    cols: [u32; 9],
    boxes: [u32; 9],
}

impl Puzzle {
    fn mark(&mut self, r: usize, c: usize, d: i64, on: bool) {
        let bit = 1u32 << d;
        let b = r / 3 * 3 + c / 3;
        for m in [&mut self.rows[r], &mut self.cols[c], &mut self.boxes[b]] {
            *m = if on { *m | bit } else { *m & !bit };
        }
        self.g[r][c] = if on { d } else { 0 };
    }

    fn solve(&mut self) -> bool {
        let mut best: Option<(usize, usize, u32)> = None;
        for r in 0..9 {
            for c in 0..9 {
                if self.g[r][c] != 0 {
                    continue;
                }
                let free = !(self.rows[r] | self.cols[c] | self.boxes[r / 3 * 3 + c / 3]) & 0x3FE;
                if best.is_none_or(|(_, _, f)| free.count_ones() < f.count_ones()) {
                    best = Some((r, c, free));
                }
            }
        }
        let Some((r, c, free)) = best else {
            return true;
        };
        for d in 1..=9 {
            if free & (1 << d) != 0 {
                self.mark(r, c, d, true);
                if self.solve() {
                    return true;
                }
                self.mark(r, c, d, false);
            }
        }
        false
    }
}

fn fill_grid(grid: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let mut p = Puzzle { g: vec![vec![0; 9]; 9], rows: [0; 9], cols: [0; 9], boxes: [0; 9] };
    for (r, row) in grid.iter().enumerate() {
        for (c, &d) in row.iter().enumerate() {
            if d != 0 {
                p.mark(r, c, d, true);
            }
        }
    }
    p.solve();
    p.g
}
