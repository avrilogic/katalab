use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn slowest_signal(n: i64, wires: Vec<Vec<i64>>, start: i64) -> i64 {
    let n = n as usize;
    let mut out = vec![Vec::new(); n];
    for w in &wires {
        out[w[0] as usize].push((w[1] as usize, w[2]));
    }
    let mut heard: Vec<Option<i64>> = vec![None; n];
    let mut queue = BinaryHeap::from([Reverse((0, start as usize))]);
    while let Some(Reverse((t, b))) = queue.pop() {
        if heard[b].is_some() {
            continue;
        }
        heard[b] = Some(t);
        for &(next, ms) in &out[b] {
            if heard[next].is_none() {
                queue.push(Reverse((t + ms, next)));
            }
        }
    }
    heard.iter().try_fold(0, |m, h| h.map(|t| m.max(t))).unwrap_or(-1)
}
