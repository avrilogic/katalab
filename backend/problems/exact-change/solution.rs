fn change_ways(coins: Vec<i64>, amount: i64) -> i64 {
    fn ways(coins: &[i64], left: i64) -> i64 {
        if left == 0 {
            return 1;
        }
        match coins.split_first() {
            Some((&c, rest)) if left > 0 => ways(rest, left - c) + ways(rest, left),
            _ => 0,
        }
    }
    let mut sorted = coins;
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    ways(&sorted, amount)
}
