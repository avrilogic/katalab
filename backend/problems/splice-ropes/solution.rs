use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn splice_cost(ropes: Vec<i64>) -> i64 {
    let mut heap: BinaryHeap<Reverse<i64>> = ropes.into_iter().map(Reverse).collect();
    let mut cost = 0;
    while heap.len() > 1 {
        let (Some(Reverse(a)), Some(Reverse(b))) = (heap.pop(), heap.pop()) else { break };
        cost += a + b;
        heap.push(Reverse(a + b));
    }
    cost
}
