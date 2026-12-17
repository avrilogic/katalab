fn window_peaks(waves: Vec<i64>, k: i64) -> Vec<i64> {
    let k = usize::try_from(k).unwrap_or(1);
    let mut out = Vec::new();
    for i in 0..=waves.len() - k {
        let mut top = waves[i];
        for &h in &waves[i + 1..i + k] {
            if h > top {
                top = h;
            }
        }
        out.push(top);
    }
    out
}
