use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn earliest_crossing(flat: Vec<Vec<i64>>) -> i64 {
    let (rows, cols) = (flat.len(), flat[0].len());
    let mut done = vec![vec![false; cols]; rows];
    let mut heap = BinaryHeap::from([Reverse((flat[0][0], 0usize, 0usize))]);
    while let Some(Reverse((t, y, x))) = heap.pop() {
        if done[y][x] {
            continue;
        }
        done[y][x] = true;
        if (y, x) == (rows - 1, cols - 1) {
            return t;
        }
        let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
        for (ny, nx) in around {
            if ny < rows && nx < cols && !done[ny][nx] {
                heap.push(Reverse((t.max(flat[ny][nx]), ny, nx)));
            }
        }
    }
    -1
}
