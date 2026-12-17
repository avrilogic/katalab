fn cheapest_plate(prices: Vec<i64>) -> i64 {
    let (mut lo, mut hi) = (0, prices.len() - 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if prices[mid] > prices[hi] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    prices[lo]
}
