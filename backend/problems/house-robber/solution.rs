fn best_route(donations: Vec<i64>) -> i64 {
    let (mut before, mut best) = (0, 0);
    for d in donations {
        (before, best) = (best, best.max(before + d));
    }
    best
}
