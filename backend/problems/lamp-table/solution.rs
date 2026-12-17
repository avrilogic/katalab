fn lamp_table(n: i64) -> Vec<i64> {
    let n = usize::try_from(n).unwrap_or(0);
    let mut counts = vec![0; n + 1];
    for i in 1..=n {
        counts[i] = counts[i >> 1] + (i & 1) as i64;
    }
    counts
}
