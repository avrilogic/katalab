fn grid_paths(floor: Vec<Vec<i64>>) -> i64 {
    let cols = floor.first().map_or(0, |r| r.len());
    if cols == 0 {
        return 0;
    }
    let mut row = vec![0i64; cols];
    row[0] = 1;
    for line in &floor {
        for c in 0..cols {
            if line[c] == 1 {
                row[c] = 0;
            } else if c > 0 {
                row[c] += row[c - 1];
            }
        }
    }
    row[cols - 1]
}
