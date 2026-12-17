fn count_ones(n: i64) -> i64 {
    let (mut n, mut count) = (n, 0);
    while n != 0 {
        n &= n - 1;
        count += 1;
    }
    count
}
