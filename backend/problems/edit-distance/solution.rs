fn typo_distance(typed: String, meant: String) -> i64 {
    let b = meant.as_bytes();
    let mut row: Vec<i64> = (0..=b.len() as i64).collect();
    for (i, a) in typed.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i as i64 + 1;
        for j in 1..=b.len() {
            let above = row[j];
            row[j] = if a == b[j - 1] { diagonal } else { 1 + diagonal.min(above).min(row[j - 1]) };
            diagonal = above;
        }
    }
    row[b.len()]
}
