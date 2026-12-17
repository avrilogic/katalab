fn all_in_runs(tiles: Vec<i64>, w: i64) -> bool {
    let mut rest = tiles;
    while let Some(&start) = rest.iter().min() {
        for v in start..start + w {
            match rest.iter().position(|&t| t == v) {
                Some(i) => {
                    rest.swap_remove(i);
                }
                None => return false,
            }
        }
    }
    true
}
