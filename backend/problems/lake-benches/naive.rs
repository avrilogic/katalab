fn best_circle(visitors: Vec<i64>) -> i64 {
    let n = visitors.len();
    if n == 1 {
        return visitors[0];
    }
    let mut best = 0;
    for cut in 0..n {
        let (mut take, mut skip) = (0, 0);
        for k in 1..n {
            let v = visitors[(cut + k) % n];
            (take, skip) = (skip + v, take.max(skip));
        }
        best = best.max(take).max(skip);
    }
    best
}
