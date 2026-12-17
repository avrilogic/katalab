# The list as KataLab hands it to you. Do not change it.
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

def drop_from_end(head, n):
    dummy = ListNode(0, head)
    lead = slow = dummy
    for _ in range(n):
        lead = lead.next
    while lead.next:
        lead, slow = lead.next, slow.next
    slow.next = slow.next.next
    return dummy.next
