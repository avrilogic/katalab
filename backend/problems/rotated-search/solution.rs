fn find_seat(seats: Vec<i64>, wanted: i64) -> i64 {
    let (mut lo, mut hi) = (0i64, seats.len() as i64 - 1);
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let (l, m, h) = (seats[lo as usize], seats[mid as usize], seats[hi as usize]);
        if m == wanted {
            return mid;
        }
        if l <= m {
            if l <= wanted && wanted < m {
                hi = mid - 1;
            } else {
                lo = mid + 1;
            }
        } else if m < wanted && wanted <= h {
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    -1
}
