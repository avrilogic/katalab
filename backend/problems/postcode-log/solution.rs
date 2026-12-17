fn distinct_codes(codes: Vec<i64>) -> Vec<i64> {
    let mut codes = codes;
    let mut k = 0;
    for i in 0..codes.len() {
        if k == 0 || codes[i] != codes[k - 1] {
            codes[k] = codes[i];
            k += 1;
        }
    }
    codes.truncate(k);
    codes
}
