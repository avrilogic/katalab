fn days_until_warmer(temps: Vec<i64>) -> Vec<i64> {
    let mut out = vec![0; temps.len()];
    let mut waiting: Vec<usize> = Vec::new();
    for (i, &t) in temps.iter().enumerate() {
        while let Some(&j) = waiting.last() {
            if temps[j] >= t {
                break;
            }
            waiting.pop();
            out[j] = (i - j) as i64;
        }
        waiting.push(i);
    }
    out
}
