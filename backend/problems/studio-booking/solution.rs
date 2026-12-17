fn add_booking(blocks: Vec<Vec<i64>>, booking: Vec<i64>) -> Vec<Vec<i64>> {
    let (mut start, mut end) = (booking[0], booking[1]);
    let mut out = Vec::with_capacity(blocks.len() + 1);
    let mut rest = blocks.into_iter().peekable();
    while let Some(block) = rest.next_if(|b| b[1] < start) {
        out.push(block);
    }
    while let Some(block) = rest.next_if(|b| b[0] <= end) {
        start = start.min(block[0]);
        end = end.max(block[1]);
    }
    out.push(vec![start, end]);
    out.extend(rest);
    out
}
