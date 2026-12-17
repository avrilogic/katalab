use std::collections::HashMap;

fn most_requested(requests: Vec<i64>, k: i64) -> Vec<i64> {
    let mut count: HashMap<i64, usize> = HashMap::new();
    for r in requests {
        *count.entry(r).or_default() += 1;
    }
    let mut songs: Vec<(usize, i64)> = count.into_iter().map(|(s, c)| (c, s)).collect();
    songs.sort_unstable_by(|a, b| b.cmp(a));
    songs.into_iter().take(k as usize).map(|(_, s)| s).collect()
}
