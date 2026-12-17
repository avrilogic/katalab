fn find_shelf(labels: Vec<i64>, wanted: i64) -> i64 {
    let (mut lo, mut hi) = (0, labels.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match labels[mid].cmp(&wanted) {
            std::cmp::Ordering::Equal => return mid as i64,
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    -1
}
