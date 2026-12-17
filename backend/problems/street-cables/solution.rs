fn cable_length(posts: Vec<Vec<i64>>) -> i64 {
    let n = posts.len();
    let mut inside = vec![false; n];
    let mut dist = vec![i64::MAX; n];
    let mut total = 0;
    if n > 0 {
        dist[0] = 0;
    }
    for _ in 0..n {
        let u = (0..n).filter(|&i| !inside[i]).min_by_key(|&i| dist[i]).unwrap_or(0);
        inside[u] = true;
        total += dist[u];
        for v in 0..n {
            if !inside[v] {
                let d = (posts[v][0] - posts[u][0]).abs() + (posts[v][1] - posts[u][1]).abs();
                dist[v] = dist[v].min(d);
            }
        }
    }
    total
}
