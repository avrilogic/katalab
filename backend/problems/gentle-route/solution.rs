use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn least_steepness(heights: Vec<Vec<i64>>) -> i64 {
    let (rows, cols) = (heights.len(), heights[0].len());
    let mut done = vec![vec![false; cols]; rows];
    let mut heap = BinaryHeap::from([Reverse((0i64, 0usize, 0usize))]);
    while let Some(Reverse((ramp, y, x))) = heap.pop() {
        if done[y][x] {
            continue;
        }
        done[y][x] = true;
        if (y, x) == (rows - 1, cols - 1) {
            return ramp;
        }
        let around = [(y + 1, x), (y.wrapping_sub(1), x), (y, x + 1), (y, x.wrapping_sub(1))];
        for (ny, nx) in around {
            if ny < rows && nx < cols && !done[ny][nx] {
                let step = (heights[ny][nx] - heights[y][x]).abs();
                heap.push(Reverse((ramp.max(step), ny, nx)));
            }
        }
    }
    -1
}
