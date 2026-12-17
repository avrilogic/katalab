#[derive(Default)]
struct Node {
    end: bool,
    next: [Option<Box<Node>>; 26],
}

fn shorten(stems: Vec<String>, sentence: String) -> String {
    let mut root = Node::default();
    for s in &stems {
        let mut node = &mut root;
        for b in s.bytes() {
            node = node.next[usize::from(b - b'a')].get_or_insert_with(Box::default);
        }
        node.end = true;
    }
    let words: Vec<&str> = sentence
        .split(' ')
        .map(|w| {
            let mut node = &root;
            for (i, b) in w.bytes().enumerate() {
                match &node.next[usize::from(b - b'a')] {
                    Some(n) if n.end => return &w[..=i],
                    Some(n) => node = n,
                    None => break,
                }
            }
            w
        })
        .collect();
    words.join(" ")
}
