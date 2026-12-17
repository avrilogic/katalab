fn count_readings(digits: String) -> i64 {
    const MOD: i64 = 1_000_000_007;
    let d = digits.as_bytes();
    let (mut prev, mut cur) = (1i64, 1i64);
    for i in 0..d.len() {
        let mut ways = if d[i] != b'0' { cur } else { 0 };
        if i > 0 && (10..=32).contains(&((d[i - 1] - b'0') * 10 + (d[i] - b'0'))) {
            ways += prev;
        }
        (prev, cur) = (cur, ways % MOD);
    }
    cur
}
