use std::cmp::Ordering;

fn neutral_trios(charges: Vec<i64>) -> i64 {
    let mut c = charges;
    c.sort_unstable();
    let n = c.len();
    let mut count = 0;
    for i in 0..n.saturating_sub(2) {
        if i > 0 && c[i] == c[i - 1] {
            continue;
        }
        let (mut lo, mut hi) = (i + 1, n - 1);
        while lo < hi {
            match (c[i] + c[lo] + c[hi]).cmp(&0) {
                Ordering::Less => lo += 1,
                Ordering::Greater => hi -= 1,
                Ordering::Equal => {
                    count += 1;
                    lo += 1;
                    while lo < hi && c[lo] == c[lo - 1] {
                        lo += 1;
                    }
                    hi -= 1;
                }
            }
        }
    }
    count
}
