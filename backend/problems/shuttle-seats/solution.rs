fn seats_enough(capacity: i64, groups: Vec<i64>, boards: Vec<i64>, rides: Vec<i64>) -> bool {
    let mut events = Vec::with_capacity(2 * groups.len());
    for ((&people, &board), &ride) in groups.iter().zip(&boards).zip(&rides) {
        events.push((board, people));
        events.push((board + ride, -people));
    }
    events.sort_unstable();
    let mut load = 0;
    events.into_iter().all(|(_, change)| {
        load += change;
        load <= capacity
    })
}
