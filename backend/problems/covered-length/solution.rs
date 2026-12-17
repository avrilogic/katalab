fn painted_length(strokes: Vec<Vec<i64>>) -> i64 {
    let mut sorted = strokes;
    sorted.sort();
    let (mut total, mut end) = (0, i64::MIN);
    for s in &sorted {
        if s[0] > end {
            total += s[1] - s[0];
            end = s[1];
        } else if s[1] > end {
            total += s[1] - end;
            end = s[1];
        }
    }
    total
}
