fn all_fit(starts: Vec<i64>, lengths: Vec<i64>) -> bool {
    let mut slots: Vec<(i64, i64)> = starts.into_iter().zip(lengths).collect();
    slots.sort_unstable();
    slots.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0)
}
