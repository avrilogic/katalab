#[derive(Default)]
struct Node {
    count: i64,
    next: [Option<Box<Node>>; 26],
}

fn count_prefixes(words: Vec<String>, prefixes: Vec<String>) -> Vec<i64> {
    let mut root = Node::default();
    for w in &words {
        let mut node = &mut root;
        for b in w.bytes() {
            node = node.next[usize::from(b - b'a')].get_or_insert_with(Box::default);
            node.count += 1;
        }
    }
    prefixes
        .iter()
        .map(|p| {
            if p.is_empty() {
                return words.len() as i64;
            }
            let mut node = &root;
            for b in p.bytes() {
                match &node.next[usize::from(b - b'a')] {
                    Some(n) => node = n,
                    None => return 0,
                }
            }
            node.count
        })
        .collect()
}
