fn all_fit(starts: Vec<i64>, lengths: Vec<i64>) -> bool {
    for i in 0..starts.len() {
        for j in i + 1..starts.len() {
            if starts[i] < starts[j] + lengths[j] && starts[j] < starts[i] + lengths[i] {
                return false;
            }
        }
    }
    true
}
