fn longest_repaint(fence: String, k: i64) -> i64 {
    let s = fence.as_bytes();
    let mut best = 0;
    for start in 0..s.len() {
        let mut count = [0i64; 26];
        let mut top = 0;
        for (length, &c) in (1..).zip(&s[start..]) {
            let i = usize::from(c - b'A');
            count[i] += 1;
            top = top.max(count[i]);
            if length - top <= k {
                best = best.max(length);
            }
        }
    }
    best
}
