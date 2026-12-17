fn longest_repaint(fence: String, k: i64) -> i64 {
    let s = fence.as_bytes();
    let k = usize::try_from(k).unwrap_or(0);
    let mut count = [0usize; 26];
    let (mut start, mut top) = (0, 0);
    for (end, &c) in s.iter().enumerate() {
        let i = usize::from(c - b'A');
        count[i] += 1;
        top = top.max(count[i]);
        if end - start + 1 - top > k {
            count[usize::from(s[start] - b'A')] -= 1;
            start += 1;
        }
    }
    (s.len() - start) as i64
}
