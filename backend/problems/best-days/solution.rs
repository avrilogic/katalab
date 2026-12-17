fn best_days(balance: Vec<i64>, k: i64) -> i64 {
    let k = usize::try_from(k).unwrap_or(1);
    let mut total: i64 = balance[..k].iter().sum();
    let mut best = total;
    for i in k..balance.len() {
        total += balance[i] - balance[i - k];
        best = best.max(total);
    }
    best
}
