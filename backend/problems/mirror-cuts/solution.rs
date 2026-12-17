fn mirror_cuts(ribbon: String) -> i64 {
    fn ways(r: &[u8], i: usize) -> i64 {
        if i == r.len() {
            return 1;
        }
        (i + 1..=r.len())
            .filter(|&j| r[i..j].iter().eq(r[i..j].iter().rev()))
            .map(|j| ways(r, j))
            .sum()
    }
    ways(ribbon.as_bytes(), 0)
}
