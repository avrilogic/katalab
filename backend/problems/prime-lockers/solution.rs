fn prime_lockers(n: i64) -> i64 {
    let n = usize::try_from(n).unwrap_or(0);
    if n < 3 {
        return 0;
    }
    let mut prime = vec![true; n];
    prime[0] = false;
    prime[1] = false;
    let mut p = 2;
    while p * p < n {
        if prime[p] {
            for m in (p * p..n).step_by(p) {
                prime[m] = false;
            }
        }
        p += 1;
    }
    prime.iter().filter(|&&is| is).count() as i64
}
