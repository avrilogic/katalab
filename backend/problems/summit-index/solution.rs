fn summit_index(heights: Vec<i64>) -> i64 {
    let (mut lo, mut hi) = (0, heights.len() - 1);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if heights[mid] < heights[mid + 1] {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo as i64
}
