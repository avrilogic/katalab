use std::collections::HashMap;

fn count_stretches(changes: Vec<i64>, gain: i64) -> i64 {
    let mut seen: HashMap<i64, i64> = HashMap::from([(0, 1)]);
    let (mut sum, mut total) = (0, 0);
    for c in changes {
        sum += c;
        total += seen.get(&(sum - gain)).copied().unwrap_or(0);
        *seen.entry(sum).or_default() += 1;
    }
    total
}
