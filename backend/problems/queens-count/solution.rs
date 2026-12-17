fn peaceful_boards(n: i64) -> i64 {
    fn place(row: i64, n: i64, cols: u32, down: u32, up: u32) -> i64 {
        if row == n {
            return 1;
        }
        let mut free = !(cols | down | up) & ((1 << n) - 1);
        let mut total = 0;
        while free != 0 {
            let bit = free & free.wrapping_neg();
            free -= bit;
            total += place(row + 1, n, cols | bit, (down | bit) << 1, (up | bit) >> 1);
        }
        total
    }
    place(0, n, 0, 0, 0)
}
