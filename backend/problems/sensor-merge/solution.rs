use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn merge_logs(logs: Vec<Vec<i64>>) -> Vec<i64> {
    // (time, log, position) of the first unused time of each log, smallest on top
    let mut heap: BinaryHeap<_> =
        logs.iter().enumerate().filter_map(|(r, log)| log.first().map(|&t| Reverse((t, r, 0)))).collect();
    let mut out = Vec::new();
    while let Some(Reverse((time, r, at))) = heap.pop() {
        out.push(time);
        if let Some(&next) = logs[r].get(at + 1) {
            heap.push(Reverse((next, r, at + 1)));
        }
    }
    out
}
