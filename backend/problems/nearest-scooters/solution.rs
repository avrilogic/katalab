use std::collections::BinaryHeap;

fn nearest_scooters(xs: Vec<i64>, ys: Vec<i64>, k: i64) -> Vec<i64> {
    let k = usize::try_from(k).unwrap_or(0);
    let mut heap = BinaryHeap::new(); // (distance, number): the worst pick on top
    for (i, (x, y)) in xs.iter().zip(&ys).enumerate() {
        heap.push((x * x + y * y, i as i64));
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut out: Vec<i64> = heap.into_iter().map(|(_, i)| i).collect();
    out.sort_unstable();
    out
}
