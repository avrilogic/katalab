fn paper_multiply(a: String, b: String) -> String {
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let mut digits = vec![0u32; x.len() + y.len()];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            let total = digits[i + j + 1] + u32::from(x[i] - b'0') * u32::from(y[j] - b'0');
            digits[i + j + 1] = total % 10;
            digits[i + j] += total / 10;
        }
    }
    let text: String = digits
        .iter()
        .skip_while(|&&d| d == 0)
        .map(|&d| char::from_digit(d, 10).unwrap_or('?'))
        .collect();
    if text.is_empty() {
        "0".to_string()
    } else {
        text
    }
}
