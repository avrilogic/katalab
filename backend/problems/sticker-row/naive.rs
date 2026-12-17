fn fewest_stickers(points: Vec<i64>) -> i64 {
    let n = points.len();
    let mut give = vec![1i64; n];
    let mut i = 0;
    while i < n {
        if i > 0 && points[i] > points[i - 1] && give[i] <= give[i - 1] {
            give[i] = give[i - 1] + 1;
            i = 0;
        } else if i + 1 < n && points[i] > points[i + 1] && give[i] <= give[i + 1] {
            give[i] = give[i + 1] + 1;
            i = 0;
        } else {
            i += 1;
        }
    }
    give.iter().sum()
}
