// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn drop_doubles(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut node = head.as_mut();
    while let Some(stamp) = node {
        while stamp.next.as_ref().is_some_and(|next| next.val == stamp.val) {
            stamp.next = stamp.next.take().and_then(|double| double.next);
        }
        node = stamp.next.as_mut();
    }
    head
}
