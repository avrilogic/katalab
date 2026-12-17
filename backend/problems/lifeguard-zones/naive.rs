fn narrowest_total(starts: Vec<i64>, widths: Vec<i64>, swimmers: Vec<i64>) -> i64 {
    let mut total = 0;
    for &q in &swimmers {
        let mut best = -1;
        for (&start, &width) in starts.iter().zip(&widths) {
            if start <= q && q < start + width && (best == -1 || width < best) {
                best = width;
            }
        }
        total += best;
    }
    total
}
