// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn reverse_train(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut prev, mut cur) = (None, head);
    while let Some(mut wagon) = cur {
        cur = wagon.next.take();
        wagon.next = prev;
        prev = Some(wagon);
    }
    prev
}
