fn shortest_cut(banner: String, word: String) -> String {
    let s = banner.as_bytes();
    let mut need = [0i64; 26];
    for &c in word.as_bytes() {
        need[usize::from(c - b'a')] += 1;
    }
    let mut missing = word.len();
    let mut best: Option<(usize, usize)> = None;
    let mut start = 0;
    for (end, &c) in s.iter().enumerate() {
        let i = usize::from(c - b'a');
        if need[i] > 0 {
            missing -= 1;
        }
        need[i] -= 1;
        while missing == 0 {
            if best.is_none_or(|(a, b)| end + 1 - start < b - a) {
                best = Some((start, end + 1));
            }
            let j = usize::from(s[start] - b'a');
            need[j] += 1;
            if need[j] > 0 {
                missing += 1;
            }
            start += 1;
        }
    }
    best.map_or_else(String::new, |(a, b)| banner[a..b].to_string())
}
