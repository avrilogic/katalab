fn cheapest_climb(tolls: Vec<i64>) -> i64 {
    let n = tolls.len() as i64;
    let mut best = i64::MAX;
    let mut stack = vec![(-1i64, 0i64)];
    while let Some((at, paid)) = stack.pop() {
        for step in [at + 1, at + 2] {
            if step >= n {
                best = best.min(paid);
            } else {
                stack.push((step, paid + tolls[step as usize]));
            }
        }
    }
    best
}
