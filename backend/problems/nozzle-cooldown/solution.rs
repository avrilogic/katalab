use std::collections::BinaryHeap;

fn fewest_slots(jobs: String, gap: i64) -> i64 {
    let mut count = [0i64; 26];
    for b in jobs.bytes() {
        count[usize::from(b - b'A')] += 1;
    }
    let mut heap: BinaryHeap<i64> = count.into_iter().filter(|&c| c > 0).collect();
    let mut slots = 0;
    while !heap.is_empty() {
        let mut taken = Vec::new();
        while (taken.len() as i64) <= gap {
            let Some(c) = heap.pop() else { break };
            taken.push(c);
        }
        let printed = taken.len() as i64;
        heap.extend(taken.into_iter().filter(|&c| c > 1).map(|c| c - 1));
        slots += if heap.is_empty() { printed } else { gap + 1 };
    }
    slots
}
