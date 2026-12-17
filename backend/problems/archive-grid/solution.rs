fn has_box(shelves: Vec<Vec<i64>>, wanted: i64) -> bool {
    let cols = shelves.first().map_or(0, |r| r.len());
    if cols == 0 {
        return false;
    }
    let (mut lo, mut hi) = (0, shelves.len() * cols);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let v = shelves[mid / cols][mid % cols];
        if v == wanted {
            return true;
        }
        if v < wanted {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    false
}
