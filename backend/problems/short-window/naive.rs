fn shortest_shift(target: i64, loads: Vec<i64>) -> i64 {
    let mut best = 0;
    for i in 0..loads.len() {
        let mut total = 0;
        for j in i..loads.len() {
            total += loads[j];
            if total >= target {
                let l = (j - i + 1) as i64;
                if best == 0 || l < best {
                    best = l;
                }
                break;
            }
        }
    }
    best
}
