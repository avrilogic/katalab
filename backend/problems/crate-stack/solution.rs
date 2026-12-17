fn stack_log(ops: Vec<String>, weights: Vec<i64>) -> Vec<i64> {
    let mut lightest: Vec<i64> = Vec::new();
    let mut out = Vec::new();
    for (op, &w) in ops.iter().zip(&weights) {
        match op.as_str() {
            "push" => lightest.push(lightest.last().map_or(w, |&m| m.min(w))),
            "pop" => {
                lightest.pop();
            }
            _ => out.extend(lightest.last()),
        }
    }
    out
}
