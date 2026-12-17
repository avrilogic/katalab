fn could_balance(line: String) -> bool {
    let (mut low, mut high) = (0i64, 0i64);
    for ch in line.bytes() {
        match ch {
            b'(' => (low, high) = (low + 1, high + 1),
            b')' => (low, high) = (low - 1, high - 1),
            _ => (low, high) = (low - 1, high + 1),
        }
        if high < 0 {
            return false;
        }
        low = low.max(0);
    }
    low == 0
}
