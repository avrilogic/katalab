// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn flip_groups(head: Option<Box<ListNode>>, k: i64) -> Option<Box<ListNode>> {
    let k = usize::try_from(k).unwrap_or(1);
    let mut done = None;
    let mut tail = &mut done;
    let mut rest = head;
    loop {
        let mut count = 0;
        let mut probe = rest.as_deref();
        while let Some(node) = probe {
            if count == k {
                break;
            }
            count += 1;
            probe = node.next.as_deref();
        }
        if count < k {
            *tail = rest;
            return done;
        }
        let mut group = None;
        for _ in 0..k {
            if let Some(mut node) = rest {
                rest = node.next.take();
                node.next = group;
                group = Some(node);
            }
        }
        *tail = group;
        for _ in 0..k {
            if let Some(node) = tail {
                tail = &mut node.next;
            }
        }
    }
}
