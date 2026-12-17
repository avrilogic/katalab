fn prime_lockers(n: i64) -> i64 {
    let mut count = 0;
    for k in 2..n {
        let mut d = 2;
        while d * d <= k && k % d != 0 {
            d += 1;
        }
        if d * d > k {
            count += 1;
        }
    }
    count
}
