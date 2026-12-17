fn reverse_bits(n: i64) -> i64 {
    let (mut n, mut result) = (n, 0);
    for _ in 0..32 {
        result = (result << 1) | (n & 1);
        n >>= 1;
    }
    result
}
