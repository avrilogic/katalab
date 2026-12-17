fn reverse_digits(x: i64) -> i64 {
    let (mut rest, mut result) = (x.abs(), 0i64);
    while rest > 0 {
        result = result * 10 + rest % 10;
        rest /= 10;
    }
    let result = result * x.signum();
    if i32::try_from(result).is_ok() {
        result
    } else {
        0
    }
}
