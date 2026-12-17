fn settles(n: i64) -> bool {
    fn step(mut x: i64) -> i64 {
        let mut s = 0;
        while x > 0 {
            s += (x % 10) * (x % 10);
            x /= 10;
        }
        s
    }
    let (mut slow, mut fast) = (n, step(n));
    while fast != 1 && slow != fast {
        slow = step(slow);
        fast = step(step(fast));
    }
    fast == 1
}
