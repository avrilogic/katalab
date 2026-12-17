fn count_keepings(banner: String, word: String) -> i64 {
    const MOD: i64 = 1_000_000_007;
    let w = word.as_bytes();
    let mut ways = vec![0i64; w.len() + 1];
    ways[0] = 1;
    for ch in banner.bytes() {
        for j in (1..=w.len()).rev() {
            if w[j - 1] == ch {
                ways[j] = (ways[j] + ways[j - 1]) % MOD;
            }
        }
    }
    ways[w.len()]
}
