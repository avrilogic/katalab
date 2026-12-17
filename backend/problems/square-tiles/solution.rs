fn largest_side(tiles: i64) -> i64 {
    let (mut lo, mut hi) = (0, tiles);
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if mid <= tiles / mid {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}
