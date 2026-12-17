fn is_tree(n: i64, pipes: Vec<Vec<i64>>) -> bool {
    let n = n as usize;
    if pipes.len() + 1 != n {
        return false;
    }
    fn find(leader: &mut [usize], mut x: usize) -> usize {
        while leader[x] != x {
            leader[x] = leader[leader[x]];
            x = leader[x];
        }
        x
    }
    let mut leader: Vec<usize> = (0..n).collect();
    for p in &pipes {
        let (a, b) = (find(&mut leader, p[0] as usize), find(&mut leader, p[1] as usize));
        if a == b {
            return false;
        }
        leader[a] = b;
    }
    true
}
