fn all_in_runs(tiles: Vec<i64>, w: i64) -> bool {
    let w = w as usize;
    if !tiles.len().is_multiple_of(w) {
        return false;
    }
    let mut sorted = tiles;
    sorted.sort_unstable();
    let mut left: Vec<(i64, i64)> = Vec::new(); // (number, tiles left)
    for v in sorted {
        match left.last_mut() {
            Some((u, k)) if *u == v => *k += 1,
            _ => left.push((v, 1)),
        }
    }
    for i in 0..left.len() {
        let (v, k) = left[i];
        if k == 0 {
            continue;
        }
        for d in 1..w {
            match left.get_mut(i + d) {
                Some((u, c)) if *u == v + d as i64 && *c >= k => *c -= k,
                _ => return false,
            }
        }
    }
    true
}
