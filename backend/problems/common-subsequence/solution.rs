fn shared_notes(first: String, second: String) -> i64 {
    let b = second.as_bytes();
    let mut prev = vec![0i64; b.len() + 1];
    for a in first.bytes() {
        let mut row = vec![0i64; b.len() + 1];
        for j in 0..b.len() {
            row[j + 1] = if a == b[j] { prev[j] + 1 } else { prev[j + 1].max(row[j]) };
        }
        prev = row;
    }
    prev[b.len()]
}
