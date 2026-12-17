fn turn_right(picture: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let n = picture.len();
    (0..n)
        .map(|c| (0..n).rev().map(|r| picture[r][c]).collect())
        .collect()
}
