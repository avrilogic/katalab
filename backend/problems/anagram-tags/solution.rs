fn is_rearrangement(written: String, printed: String) -> bool {
    let mut count = [0i64; 26];
    for b in written.bytes() {
        count[usize::from(b - b'a')] += 1;
    }
    for b in printed.bytes() {
        count[usize::from(b - b'a')] -= 1;
    }
    count.iter().all(|&c| c == 0)
}
