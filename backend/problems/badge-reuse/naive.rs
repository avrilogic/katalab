fn has_repeat(badges: Vec<i64>) -> bool {
    for i in 0..badges.len() {
        for j in i + 1..badges.len() {
            if badges[i] == badges[j] {
                return true;
            }
        }
    }
    false
}
