fn rooms_needed(bookings: Vec<Vec<i64>>) -> i64 {
    let mut events: Vec<(i64, i64)> = bookings.iter().flat_map(|b| [(b[0], 1), (b[1], -1)]).collect();
    // At the same minute an end (-1) comes before a start (1).
    events.sort_unstable();
    let (mut best, mut running) = (0, 0);
    for (_, change) in events {
        running += change;
        best = best.max(running);
    }
    best
}
