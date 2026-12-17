use std::collections::HashSet;

fn longest_run(serials: Vec<i64>) -> i64 {
    let have: HashSet<i64> = serials.into_iter().collect();
    let mut best = 0;
    for &x in &have {
        if have.contains(&(x - 1)) {
            continue;
        }
        let mut length = 1;
        while have.contains(&(x + length)) {
            length += 1;
        }
        best = best.max(length);
    }
    best
}
