fn start_station(charge: Vec<i64>, drain: Vec<i64>) -> i64 {
    if charge.iter().sum::<i64>() < drain.iter().sum::<i64>() {
        return -1;
    }
    let (mut start, mut tank) = (0, 0);
    for i in 0..charge.len() {
        tank += charge[i] - drain[i];
        if tank < 0 {
            start = i + 1;
            tank = 0;
        }
    }
    start as i64
}
