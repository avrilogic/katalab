fn shared_minutes(first: Vec<Vec<i64>>, second: Vec<Vec<i64>>) -> i64 {
    let (mut i, mut j, mut total) = (0, 0, 0);
    while i < first.len() && j < second.len() {
        let start = first[i][0].max(second[j][0]);
        let end = first[i][1].min(second[j][1]);
        total += (end - start).max(0);
        if first[i][1] < second[j][1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    total
}
