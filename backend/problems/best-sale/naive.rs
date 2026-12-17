fn best_profit(prices: Vec<i64>) -> i64 {
    let mut best = 0;
    for i in 0..prices.len() {
        for j in i + 1..prices.len() {
            best = best.max(prices[j] - prices[i]);
        }
    }
    best
}
