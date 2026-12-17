const BITS: u32 = 40;

fn widest_xor(seeds: Vec<i64>) -> i64 {
    let mut next = Vec::with_capacity(seeds.len() * BITS as usize + 1);
    next.push([0u32; 2]); // 0 is the root and means "none"
    let mut best = 0;
    for (i, &s) in seeds.iter().enumerate() {
        if i > 0 {
            let (mut node, mut got) = (0, 0);
            for bit in (0..BITS).rev() {
                let want = ((s >> bit) & 1 ^ 1) as usize;
                if next[node][want] != 0 {
                    got |= 1 << bit;
                    node = next[node][want] as usize;
                } else {
                    node = next[node][want ^ 1] as usize;
                }
            }
            best = best.max(got);
        }
        let mut node = 0;
        for bit in (0..BITS).rev() {
            let b = ((s >> bit) & 1) as usize;
            if next[node][b] == 0 {
                next[node][b] = next.len() as u32;
                next.push([0; 2]);
            }
            node = next[node][b] as usize;
        }
    }
    best
}
