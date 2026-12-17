use std::collections::VecDeque;

fn window_peaks(waves: Vec<i64>, k: i64) -> Vec<i64> {
    let k = usize::try_from(k).unwrap_or(1);
    let mut out = Vec::new();
    let mut window: VecDeque<usize> = VecDeque::new();
    for (i, &h) in waves.iter().enumerate() {
        while window.back().is_some_and(|&j| waves[j] <= h) {
            window.pop_back();
        }
        window.push_back(i);
        if window.front().is_some_and(|&j| j + k <= i) {
            window.pop_front();
        }
        if i + 1 >= k {
            out.push(waves[window[0]]);
        }
    }
    out
}
