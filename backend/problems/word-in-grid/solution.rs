fn hidden_word(board: Vec<String>, word: String) -> bool {
    fn trace(b: &[Vec<u8>], w: &[u8], used: &mut Vec<Vec<bool>>, r: usize, c: usize) -> bool {
        if w.is_empty() {
            return true;
        }
        if r >= b.len() || c >= b[r].len() || used[r][c] || b[r][c] != w[0] {
            return false;
        }
        used[r][c] = true;
        let found = trace(b, &w[1..], used, r + 1, c)
            || trace(b, &w[1..], used, r.wrapping_sub(1), c)
            || trace(b, &w[1..], used, r, c + 1)
            || trace(b, &w[1..], used, r, c.wrapping_sub(1));
        used[r][c] = false;
        found
    }
    let b: Vec<Vec<u8>> = board.iter().map(|r| r.bytes().collect()).collect();
    let mut used: Vec<Vec<bool>> = b.iter().map(|r| vec![false; r.len()]).collect();
    if word.is_empty() {
        return true;
    }
    (0..b.len()).any(|r| (0..b[r].len()).any(|c| trace(&b, word.as_bytes(), &mut used, r, c)))
}
