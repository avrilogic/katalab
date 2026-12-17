# The list as KataLab hands it to you. Do not change it.
class ListNode:
    def __init__(self, val=0, next=None):
        self.val = val
        self.next = next

def drop_doubles(head):
    node = head
    while node is not None:
        while node.next is not None and node.next.val == node.val:
            node.next = node.next.next
        node = node.next
    return head
