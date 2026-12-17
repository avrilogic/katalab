fn lone_label(codes: Vec<i64>) -> i64 {
    let (mut ones, mut twos) = (0, 0);
    for c in codes {
        ones = (ones ^ c) & !twos;
        twos = (twos ^ c) & !ones;
    }
    ones
}
