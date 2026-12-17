#[derive(Default)]
struct Node {
    end: bool,
    next: [Option<Box<Node>>; 26],
}

impl Node {
    fn fits(&self, p: &[u8]) -> bool {
        match p.split_first() {
            None => self.end,
            Some((b'.', rest)) => self.next.iter().flatten().any(|c| c.fits(rest)),
            Some((&b, rest)) => self.next[usize::from(b - b'a')].as_ref().is_some_and(|c| c.fits(rest)),
        }
    }
}

fn pattern_hits(words: Vec<String>, patterns: Vec<String>) -> Vec<i64> {
    let mut root = Node::default();
    for w in &words {
        let mut node = &mut root;
        for b in w.bytes() {
            node = node.next[usize::from(b - b'a')].get_or_insert_with(Box::default);
        }
        node.end = true;
    }
    patterns.iter().map(|p| i64::from(root.fits(p.as_bytes()))).collect()
}
