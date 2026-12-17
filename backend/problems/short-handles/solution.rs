#[derive(Default)]
struct Node {
    count: i64,
    next: [Option<Box<Node>>; 26],
}

fn mention_lengths(names: Vec<String>) -> Vec<i64> {
    let mut root = Node::default();
    for name in &names {
        let mut node = &mut root;
        for b in name.bytes() {
            node = node.next[usize::from(b - b'a')].get_or_insert_with(Box::default);
            node.count += 1;
        }
    }
    names
        .iter()
        .map(|name| {
            let mut node = &root;
            let mut length = 0;
            for b in name.bytes() {
                let Some(next) = &node.next[usize::from(b - b'a')] else { break };
                node = next;
                length += 1;
                if node.count == 1 {
                    break;
                }
            }
            length
        })
        .collect()
}
