fn fewest_coins(coins: Vec<i64>, amount: i64) -> i64 {
    let amount = amount as usize;
    let none = amount + 1;
    let mut fewest = vec![none; amount + 1];
    fewest[0] = 0;
    for a in 1..=amount {
        for &c in &coins {
            let c = c as usize;
            if c <= a && fewest[a - c] + 1 < fewest[a] {
                fewest[a] = fewest[a - c] + 1;
            }
        }
    }
    if fewest[amount] == none { -1 } else { fewest[amount] as i64 }
}
