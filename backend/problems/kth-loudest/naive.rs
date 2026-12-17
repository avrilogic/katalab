fn kth_loudest(levels: Vec<i64>, k: i64) -> i64 {
    let mut rest = levels;
    for _ in 1..k {
        let at = (0..rest.len()).max_by_key(|&i| rest[i]).unwrap_or(0);
        rest.swap_remove(at);
    }
    rest.into_iter().max().unwrap_or(0)
}
