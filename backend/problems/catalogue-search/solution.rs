fn matches(code: String, pattern: String) -> bool {
    let (c, p) = (code.as_bytes(), pattern.as_bytes());
    let (n, m) = (c.len(), p.len());
    let mut ok = vec![vec![false; m + 1]; n + 1];
    ok[n][m] = true;
    for i in (0..=n).rev() {
        for j in (0..m).rev() {
            let first = i < n && (p[j] == c[i] || p[j] == b'.');
            ok[i][j] = if j + 1 < m && p[j + 1] == b'*' {
                ok[i][j + 2] || (first && ok[i + 1][j])
            } else {
                first && ok[i + 1][j + 1]
            };
        }
    }
    ok[0][0]
}
