use std::collections::BinaryHeap;

fn last_block(blocks: Vec<i64>) -> i64 {
    let mut heap: BinaryHeap<i64> = blocks.into_iter().collect();
    while heap.len() > 1 {
        let a = heap.pop().unwrap_or(0);
        let b = heap.pop().unwrap_or(0);
        if a != b {
            heap.push(a - b);
        }
    }
    heap.pop().unwrap_or(0)
}
