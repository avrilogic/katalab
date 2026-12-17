fn median_total(guesses: Vec<i64>) -> i64 {
    let mut total = 0;
    for m in 1..=guesses.len() {
        let mut sorted = guesses[..m].to_vec();
        sorted.sort_unstable();
        total += sorted[(m - 1) / 2];
    }
    total
}
