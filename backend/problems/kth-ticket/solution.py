# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def kth_ticket(root, k):
    stack, n = [], root
    while n or stack:
        while n:
            stack.append(n)
            n = n.left
        n = stack.pop()
        k -= 1
        if k == 0:
            return n.val
        n = n.right
    return 0
