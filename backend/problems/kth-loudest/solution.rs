use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn kth_loudest(levels: Vec<i64>, k: i64) -> i64 {
    let k = usize::try_from(k).unwrap_or(1);
    let mut heap = BinaryHeap::new();
    for v in levels {
        heap.push(Reverse(v));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.peek().map_or(0, |r| r.0)
}
