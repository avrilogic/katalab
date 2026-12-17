fn nearest_scooters(xs: Vec<i64>, ys: Vec<i64>, k: i64) -> Vec<i64> {
    let dist: Vec<i64> = xs.iter().zip(&ys).map(|(x, y)| x * x + y * y).collect();
    let mut out = Vec::new();
    for (i, &di) in dist.iter().enumerate() {
        let closer = dist.iter().enumerate().filter(|&(j, &dj)| dj < di || (dj == di && j < i)).count();
        if (closer as i64) < k {
            out.push(i as i64);
        }
    }
    out
}
