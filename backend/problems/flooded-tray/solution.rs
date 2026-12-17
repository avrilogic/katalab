fn after_flood(tray: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let mut tray = tray;
    if tray.is_empty() {
        return tray;
    }
    let (rows, cols) = (tray.len(), tray[0].len());
    let first_row = tray[0].contains(&0);
    let first_col = tray.iter().any(|row| row[0] == 0);
    for r in 1..rows {
        for c in 1..cols {
            if tray[r][c] == 0 {
                tray[r][0] = 0;
                tray[0][c] = 0;
            }
        }
    }
    for r in 1..rows {
        for c in 1..cols {
            if tray[r][0] == 0 || tray[0][c] == 0 {
                tray[r][c] = 0;
            }
        }
    }
    if first_row {
        tray[0].fill(0);
    }
    if first_col {
        for row in &mut tray {
            row[0] = 0;
        }
    }
    tray
}
