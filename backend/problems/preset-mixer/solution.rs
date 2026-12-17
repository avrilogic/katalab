fn can_reach(presets: Vec<Vec<i64>>, goal: Vec<i64>) -> bool {
    let mut got = [false; 3];
    for p in &presets {
        if (0..3).all(|k| p[k] <= goal[k]) {
            for k in 0..3 {
                got[k] |= p[k] == goal[k];
            }
        }
    }
    got.iter().all(|&g| g)
}
