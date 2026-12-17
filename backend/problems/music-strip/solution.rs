fn count_snippets(strip: String) -> i64 {
    let notes = strip.as_bytes();
    let mut next = vec![[0u32; 26]]; // suffix trie; 0 is the root
    for i in 0..notes.len() {
        let mut node = 0;
        for &b in &notes[i..] {
            let c = usize::from(b - b'a');
            if next[node][c] == 0 {
                next[node][c] = next.len() as u32;
                next.push([0; 26]);
            }
            node = next[node][c] as usize;
        }
    }
    next.len() as i64 - 1
}
