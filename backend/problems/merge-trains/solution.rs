// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn merge_queues(first: Option<Box<ListNode>>, second: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    match (first, second) {
        (None, rest) | (rest, None) => rest,
        (Some(mut a), Some(mut b)) => {
            if a.val <= b.val {
                a.next = merge_queues(a.next.take(), Some(b));
                Some(a)
            } else {
                b.next = merge_queues(Some(a), b.next.take());
                Some(b)
            }
        }
    }
}
