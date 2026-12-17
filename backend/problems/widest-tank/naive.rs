fn widest_tank(walls: Vec<i64>) -> i64 {
    let mut best = 0;
    for i in 0..walls.len() {
        for j in i + 1..walls.len() {
            best = best.max((j - i) as i64 * walls[i].min(walls[j]));
        }
    }
    best
}
