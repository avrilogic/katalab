fn neutral_trios(charges: Vec<i64>) -> i64 {
    let mut c = charges;
    c.sort_unstable();
    let n = c.len();
    let mut count = 0;
    for i in 0..n {
        if i > 0 && c[i] == c[i - 1] {
            continue;
        }
        for j in i + 1..n {
            if j > i + 1 && c[j] == c[j - 1] {
                continue;
            }
            for k in j + 1..n {
                if k > j + 1 && c[k] == c[k - 1] {
                    continue;
                }
                if c[i] + c[j] + c[k] == 0 {
                    count += 1;
                }
            }
        }
    }
    count
}
