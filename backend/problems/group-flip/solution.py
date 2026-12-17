# The list as KataLab hands it to you. Do not change it.
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

def flip_groups(head, k):
    dummy = ListNode(0, head)
    tail = dummy
    while True:
        probe = tail.next
        for _ in range(k):
            if probe is None:
                return dummy.next
            probe = probe.next
        first = cur = tail.next
        prev = probe
        for _ in range(k):
            cur.next, prev, cur = prev, cur, cur.next
        tail.next = prev
        tail = first
