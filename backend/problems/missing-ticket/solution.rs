fn missing_ticket(tickets: Vec<i64>) -> i64 {
    let mut x = tickets.len() as i64;
    for (i, &t) in tickets.iter().enumerate() {
        x ^= i as i64 ^ t;
    }
    x
}
