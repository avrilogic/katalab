// The list as KataLab hands it to you. Do not change it.
pub struct ListNode {
    pub val: i64,
    pub next: Option<Box<ListNode>>,
}

fn add_counters(first: Option<Box<ListNode>>, second: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut digits = Vec::new();
    let (mut a, mut b) = (first.as_deref(), second.as_deref());
    let mut carry = 0;
    while a.is_some() || b.is_some() || carry > 0 {
        let mut total = carry;
        if let Some(node) = a {
            total += node.val;
            a = node.next.as_deref();
        }
        if let Some(node) = b {
            total += node.val;
            b = node.next.as_deref();
        }
        digits.push(total % 10);
        carry = total / 10;
    }
    digits
        .into_iter()
        .rev()
        .fold(None, |next, val| Some(Box::new(ListNode { val, next })))
}
