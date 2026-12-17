fn longest_run(serials: Vec<i64>) -> i64 {
    let mut best = 0;
    for &x in &serials {
        let mut length = 1;
        while serials.contains(&(x + length)) {
            length += 1;
        }
        best = best.max(length);
    }
    best
}
