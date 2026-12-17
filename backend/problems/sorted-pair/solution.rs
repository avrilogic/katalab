fn sorted_pair(prices: Vec<i64>, budget: i64) -> Vec<i64> {
    if prices.is_empty() {
        return vec![];
    }
    let (mut i, mut j) = (0, prices.len() - 1);
    while i < j {
        let total = prices[i] + prices[j];
        if total == budget {
            return vec![i as i64, j as i64];
        }
        if total < budget {
            i += 1;
        } else {
            j -= 1;
        }
    }
    vec![]
}
