fn widest_tank(walls: Vec<i64>) -> i64 {
    let mut best = 0;
    if walls.is_empty() {
        return 0;
    }
    let (mut i, mut j) = (0, walls.len() - 1);
    while i < j {
        best = best.max((j - i) as i64 * walls[i].min(walls[j]));
        if walls[i] < walls[j] {
            i += 1;
        } else {
            j -= 1;
        }
    }
    best
}
