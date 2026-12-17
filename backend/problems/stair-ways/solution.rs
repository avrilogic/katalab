fn stair_ways(steps: i64) -> i64 {
    let (mut here, mut ahead) = (1i64, 1i64);
    for _ in 0..steps {
        (here, ahead) = (ahead, here + ahead);
    }
    here
}
