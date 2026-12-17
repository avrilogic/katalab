use std::collections::HashMap;

fn parcel_pair(weights: Vec<i64>, limit: i64) -> Vec<i64> {
    let mut first: HashMap<i64, usize> = HashMap::new();
    for (j, &w) in weights.iter().enumerate() {
        if let Some(&i) = first.get(&(limit - w)) {
            return vec![i as i64, j as i64];
        }
        first.entry(w).or_insert(j);
    }
    vec![]
}
