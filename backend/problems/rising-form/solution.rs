fn longest_rise(points: Vec<i64>) -> i64 {
    let mut tails: Vec<i64> = Vec::new();
    for p in points {
        let i = tails.partition_point(|&t| t < p);
        if i == tails.len() {
            tails.push(p);
        } else {
            tails[i] = p;
        }
    }
    tails.len() as i64
}
