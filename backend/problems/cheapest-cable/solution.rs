fn cheapest_network(n: i64, cables: Vec<Vec<i64>>) -> i64 {
    fn root(p: &mut Vec<usize>, mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut parent: Vec<usize> = (0..n as usize).collect();
    let mut sorted = cables;
    sorted.sort_by_key(|c| c[2]);
    let (mut total, mut links) = (0, 0);
    for c in &sorted {
        let (ra, rb) = (root(&mut parent, c[0] as usize), root(&mut parent, c[1] as usize));
        if ra != rb {
            parent[ra] = rb;
            total += c[2];
            links += 1;
        }
    }
    if links == n - 1 { total } else { -1 }
}
