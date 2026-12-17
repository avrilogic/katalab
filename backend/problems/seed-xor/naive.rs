fn widest_xor(seeds: Vec<i64>) -> i64 {
    let mut best = 0;
    for i in 0..seeds.len() {
        for j in i + 1..seeds.len() {
            best = best.max(seeds[i] ^ seeds[j]);
        }
    }
    best
}
