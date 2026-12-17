use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn narrowest_total(starts: Vec<i64>, widths: Vec<i64>, swimmers: Vec<i64>) -> i64 {
    let mut zones: Vec<(i64, i64)> = starts.into_iter().zip(widths).collect();
    zones.sort_unstable();
    let mut swimmers = swimmers;
    swimmers.sort_unstable();
    let mut heap = BinaryHeap::new();
    let (mut i, mut total) = (0, 0);
    for q in swimmers {
        while i < zones.len() && zones[i].0 <= q {
            let (start, width) = zones[i];
            heap.push(Reverse((width, start + width - 1)));
            i += 1;
        }
        while heap.peek().is_some_and(|Reverse((_, end))| *end < q) {
            heap.pop();
        }
        total += heap.peek().map_or(-1, |Reverse((width, _))| *width);
    }
    total
}
