fn cut_train(wagons: String) -> Vec<i64> {
    let w = wagons.as_bytes();
    let mut last = [0usize; 256];
    for (i, &c) in w.iter().enumerate() {
        last[c as usize] = i;
    }
    let (mut parts, mut start, mut end) = (Vec::new(), 0, 0);
    for (i, &c) in w.iter().enumerate() {
        end = end.max(last[c as usize]);
        if i == end {
            parts.push((end - start + 1) as i64);
            start = i + 1;
        }
    }
    parts
}
