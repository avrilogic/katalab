fn lonely_sock(socks: Vec<i64>) -> i64 {
    socks.into_iter().fold(0, |x, s| x ^ s)
}
