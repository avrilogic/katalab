fn remaining_carts(carts: Vec<i64>) -> Vec<i64> {
    let mut stack: Vec<i64> = Vec::new();
    for c in carts {
        let mut alive = true;
        while alive && c < 0 {
            match stack.last() {
                Some(&east) if east > 0 => {
                    if east <= -c {
                        stack.pop();
                    }
                    if east >= -c {
                        alive = false;
                    }
                }
                _ => break,
            }
        }
        if alive {
            stack.push(c);
        }
    }
    stack
}
