use std::collections::VecDeque;

// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn alternate_ends(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut nodes = VecDeque::new();
    let mut rest = head;
    while let Some(mut node) = rest {
        rest = node.next.take();
        nodes.push_back(node);
    }
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(node) = nodes.pop_front() {
        order.push(node);
        if let Some(node) = nodes.pop_back() {
            order.push(node);
        }
    }
    order.into_iter().rev().fold(None, |next, mut node| {
        node.next = next;
        Some(node)
    })
}
