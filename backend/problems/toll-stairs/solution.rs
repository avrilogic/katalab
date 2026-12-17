fn cheapest_climb(tolls: Vec<i64>) -> i64 {
    let (mut a, mut b) = (0, 0);
    for t in tolls {
        (a, b) = (b, a.min(b) + t);
    }
    a.min(b)
}
