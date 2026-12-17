fn shortest_cut(banner: String, word: String) -> String {
    let s = banner.as_bytes();
    let mut need = [0i64; 26];
    for &c in word.as_bytes() {
        need[usize::from(c - b'a')] += 1;
    }
    let mut best: Option<&str> = None;
    for start in 0..s.len() {
        let mut have = [0i64; 26];
        for end in start..s.len() {
            have[usize::from(s[end] - b'a')] += 1;
            if have.iter().zip(&need).all(|(h, n)| h >= n) {
                if best.is_none_or(|b| end + 1 - start < b.len()) {
                    best = Some(&banner[start..=end]);
                }
                break;
            }
        }
    }
    best.unwrap_or("").to_string()
}
