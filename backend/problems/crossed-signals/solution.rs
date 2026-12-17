fn is_mix(first: String, second: String, heard: String) -> bool {
    let (a, b, h) = (first.as_bytes(), second.as_bytes(), heard.as_bytes());
    if a.len() + b.len() != h.len() {
        return false;
    }
    let mut ok = vec![false; b.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            ok[j] = if i == 0 && j == 0 {
                true
            } else {
                let c = h[i + j - 1];
                (i > 0 && ok[j] && a[i - 1] == c) || (j > 0 && ok[j - 1] && b[j - 1] == c)
            };
        }
    }
    ok[b.len()]
}
