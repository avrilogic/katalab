fn fewest_rafts(weights: Vec<i64>, limit: i64) -> i64 {
    let mut w = weights;
    let mut rafts = 0;
    while let Some(heavy) = (0..w.len()).max_by_key(|&i| w[i]) {
        let h = w.remove(heavy);
        rafts += 1;
        if let Some(light) = (0..w.len()).min_by_key(|&i| w[i]) {
            if h + w[light] <= limit {
                w.remove(light);
            }
        }
    }
    rafts
}
