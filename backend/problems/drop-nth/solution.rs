// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn drop_from_end(head: Option<Box<ListNode>>, n: i64) -> Option<Box<ListNode>> {
    let mut length = 0;
    let mut node = head.as_ref();
    while let Some(x) = node {
        length += 1;
        node = x.next.as_ref();
    }
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let mut cur = &mut dummy;
    for _ in 0..length - n {
        cur = cur.next.as_mut().unwrap();
    }
    let removed = cur.next.take();
    cur.next = removed.and_then(|r| r.next);
    dummy.next
}
