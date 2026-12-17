fn evaluate(tokens: Vec<String>) -> i64 {
    let mut stack: Vec<i64> = Vec::new();
    for t in &tokens {
        match t.as_str() {
            "+" | "-" | "*" | "/" => {
                let b = stack.pop().unwrap_or(0);
                let a = stack.pop().unwrap_or(0);
                stack.push(match t.as_str() {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    _ => a / b,
                });
            }
            number => stack.push(number.parse().unwrap_or(0)),
        }
    }
    stack.pop().unwrap_or(0)
}
