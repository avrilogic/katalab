struct Hunt {
    cells: Vec<Vec<u8>>,
    next: Vec<[usize; 26]>, // trie; 0 is the root and means "no child"
    reached: Vec<bool>,     // the prefix of this node occurs in the grid
}

impl Hunt {
    fn walk(&mut self, r: usize, c: usize, node: usize) {
        let Some(&letter) = self.cells.get(r).and_then(|row| row.get(c)) else { return };
        if letter == b'#' {
            return;
        }
        let child = self.next[node][usize::from(letter - b'a')];
        if child == 0 {
            return;
        }
        self.reached[child] = true;
        self.cells[r][c] = b'#'; // on the current path
        self.walk(r + 1, c, child);
        self.walk(r.wrapping_sub(1), c, child);
        self.walk(r, c + 1, child);
        self.walk(r, c.wrapping_sub(1), child);
        self.cells[r][c] = letter;
    }
}

fn found_words(grid: Vec<String>, words: Vec<String>) -> Vec<i64> {
    let mut next = vec![[0usize; 26]];
    let mut ends = Vec::with_capacity(words.len());
    for w in &words {
        let mut n = 0;
        for b in w.bytes() {
            let c = usize::from(b - b'a');
            if next[n][c] == 0 {
                next[n][c] = next.len();
                next.push([0; 26]);
            }
            n = next[n][c];
        }
        ends.push(n);
    }
    let reached = vec![false; next.len()];
    let cells = grid.into_iter().map(String::into_bytes).collect();
    let mut hunt = Hunt { cells, next, reached };
    for r in 0..hunt.cells.len() {
        for c in 0..hunt.cells[r].len() {
            hunt.walk(r, c, 0);
        }
    }
    (0..ends.len()).filter(|&i| ends[i] != 0 && hunt.reached[ends[i]]).map(|i| i as i64).collect()
}
