fn tour_order(cases: Vec<Vec<i64>>) -> Vec<i64> {
    let mut out = Vec::new();
    if cases.is_empty() {
        return out;
    }
    let (mut top, mut bottom) = (0i64, cases.len() as i64 - 1);
    let (mut left, mut right) = (0i64, cases[0].len() as i64 - 1);
    let at = |r: i64, c: i64| cases[r as usize][c as usize];
    while top <= bottom && left <= right {
        for c in left..=right {
            out.push(at(top, c));
        }
        top += 1;
        for r in top..=bottom {
            out.push(at(r, right));
        }
        right -= 1;
        if top <= bottom {
            for c in (left..=right).rev() {
                out.push(at(bottom, c));
            }
            bottom -= 1;
        }
        if left <= right {
            for r in (top..=bottom).rev() {
                out.push(at(r, left));
            }
            left += 1;
        }
    }
    out
}
