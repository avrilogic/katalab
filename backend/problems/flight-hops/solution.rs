fn cheapest_trip(n: i64, flights: Vec<Vec<i64>>, origin: i64, target: i64, stops: i64) -> i64 {
    let mut price = vec![i64::MAX; n as usize];
    price[origin as usize] = 0;
    for _ in 0..=stops {
        let mut next = price.clone();
        for f in &flights {
            let (a, b) = (f[0] as usize, f[1] as usize);
            if price[a] != i64::MAX && price[a] + f[2] < next[b] {
                next[b] = price[a] + f[2];
            }
        }
        price = next;
    }
    if price[target as usize] == i64::MAX { -1 } else { price[target as usize] }
}
