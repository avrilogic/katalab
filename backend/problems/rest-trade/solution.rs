fn best_with_rest(prices: Vec<i64>) -> i64 {
    let Some(&first) = prices.first() else {
        return 0;
    };
    let (mut hold, mut sold, mut free) = (-first, 0, 0);
    for &p in &prices[1..] {
        (hold, sold, free) = (hold.max(free - p), hold + p, free.max(sold));
    }
    sold.max(free)
}
