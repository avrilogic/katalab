fn fewest_cancellations(bookings: Vec<Vec<i64>>) -> i64 {
    let mut sorted = bookings;
    sorted.sort_by_key(|b| b[1]);
    let mut kept = 0;
    let mut end = i64::MIN;
    for b in &sorted {
        if b[0] >= end {
            kept += 1;
            end = b[1];
        }
    }
    sorted.len() as i64 - kept
}
