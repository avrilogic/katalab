fn even_loads(crates: Vec<i64>) -> bool {
    let total: i64 = crates.iter().sum();
    if total % 2 != 0 {
        return false;
    }
    let half = (total / 2) as usize;
    let mut reach = vec![false; half + 1];
    reach[0] = true;
    for w in crates {
        let w = w as usize;
        for s in (w..=half).rev() {
            if reach[s - w] {
                reach[s] = true;
            }
        }
    }
    reach[half]
}
