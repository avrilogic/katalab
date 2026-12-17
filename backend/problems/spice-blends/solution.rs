use std::collections::HashSet;

fn count_blends(labels: Vec<String>) -> i64 {
    let blends: HashSet<Vec<u8>> = labels
        .into_iter()
        .map(|label| {
            let mut key = label.into_bytes();
            key.sort_unstable();
            key
        })
        .collect();
    blends.len() as i64
}
