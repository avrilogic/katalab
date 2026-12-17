use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn median_total(guesses: Vec<i64>) -> i64 {
    let mut low = BinaryHeap::new(); // lower half, largest on top
    let mut high = BinaryHeap::new(); // upper half, smallest on top
    let mut total = 0;
    for g in guesses {
        if low.peek().is_none_or(|&top| g <= top) {
            low.push(g);
        } else {
            high.push(Reverse(g));
        }
        if low.len() > high.len() + 1 {
            high.extend(low.pop().map(Reverse));
        } else if high.len() > low.len() {
            low.extend(high.pop().map(|r| r.0));
        }
        total += low.peek().copied().unwrap_or(0);
    }
    total
}
