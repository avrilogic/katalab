# The list as KataLab hands it to you. Do not change it.
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

def from_middle(head):
    slow = fast = head
    while fast is not None and fast.next is not None:
        slow, fast = slow.next, fast.next.next
    return slow
