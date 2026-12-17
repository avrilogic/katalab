fn best_profit(prices: Vec<i64>) -> i64 {
    let mut best = 0;
    let mut low = i64::MAX;
    for p in prices {
        if low != i64::MAX {
            best = best.max(p - low);
        }
        low = low.min(p);
    }
    best
}
