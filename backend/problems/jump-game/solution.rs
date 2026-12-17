fn can_cross(stones: Vec<i64>) -> bool {
    let mut far = 0i64;
    for (i, &s) in stones.iter().enumerate() {
        let i = i as i64;
        if i > far {
            return false;
        }
        far = far.max(i + s);
    }
    true
}
