fn power_mod(base: i64, exponent: i64, modulus: i64) -> i64 {
    let (mut result, mut b, mut e) = (1 % modulus, base % modulus, exponent);
    while e > 0 {
        if e & 1 == 1 {
            result = result * b % modulus;
        }
        b = b * b % modulus;
        e >>= 1;
    }
    result
}
