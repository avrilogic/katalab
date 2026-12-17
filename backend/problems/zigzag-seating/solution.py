# The list as KataLab hands it to you. Do not change it.
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

def alternate_ends(head):
    if head is None:
        return None
    slow = fast = head
    while fast.next is not None and fast.next.next is not None:
        slow, fast = slow.next, fast.next.next
    back, slow.next = slow.next, None
    prev = None
    while back is not None:
        back.next, prev, back = prev, back, back.next
    front, back = head, prev
    while back is not None:
        front.next, back.next, front, back = back, front.next, front.next, back.next
    return head
