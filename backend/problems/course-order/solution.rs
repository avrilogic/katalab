fn can_plan(n: i64, needs: Vec<Vec<i64>>) -> bool {
    let n = n as usize;
    let mut open = vec![0usize; n];
    let mut after = vec![Vec::new(); n];
    for e in &needs {
        after[e[1] as usize].push(e[0] as usize);
        open[e[0] as usize] += 1;
    }
    let mut ready: Vec<usize> = (0..n).filter(|&i| open[i] == 0).collect();
    let mut taken = 0;
    while let Some(w) = ready.pop() {
        taken += 1;
        for &next in &after[w] {
            open[next] -= 1;
            if open[next] == 0 {
                ready.push(next);
            }
        }
    }
    taken == n
}
