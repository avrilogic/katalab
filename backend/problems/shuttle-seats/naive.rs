fn seats_enough(capacity: i64, groups: Vec<i64>, boards: Vec<i64>, rides: Vec<i64>) -> bool {
    for &b in &boards {
        let mut load = 0;
        for i in 0..groups.len() {
            if boards[i] <= b && b < boards[i] + rides[i] {
                load += groups[i];
            }
        }
        if load > capacity {
            return false;
        }
    }
    true
}
