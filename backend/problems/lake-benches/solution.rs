fn row(vals: &[i64]) -> i64 {
    let (mut take, mut skip) = (0, 0);
    for &v in vals {
        (take, skip) = (skip + v, take.max(skip));
    }
    take.max(skip)
}

fn best_circle(visitors: Vec<i64>) -> i64 {
    match visitors.len() {
        0 => 0,
        1 => visitors[0],
        n => row(&visitors[1..]).max(row(&visitors[..n - 1])),
    }
}
