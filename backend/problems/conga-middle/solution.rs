// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn from_middle(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut length = 0;
    let mut node = head.as_deref();
    while let Some(dancer) = node {
        length += 1;
        node = dancer.next.as_deref();
    }
    let mut line = head;
    for _ in 0..length / 2 {
        line = line.and_then(|dancer| dancer.next);
    }
    line
}
