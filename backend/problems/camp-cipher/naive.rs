fn count_readings(digits: String) -> i64 {
    let d = digits.as_bytes();
    let mut count = 0i64;
    let mut stack = vec![0usize];
    while let Some(i) = stack.pop() {
        if i == d.len() {
            count = (count + 1) % 1_000_000_007;
        } else if d[i] != b'0' {
            stack.push(i + 1);
            if i + 1 < d.len() && (10..=32).contains(&((d[i] - b'0') * 10 + (d[i + 1] - b'0'))) {
                stack.push(i + 2);
            }
        }
    }
    count
}
