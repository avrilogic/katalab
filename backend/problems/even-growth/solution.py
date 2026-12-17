# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def even_height(n):
    """The height of n, or -1 if some fork below is uneven."""
    if n is None:
        return 0
    l, r = even_height(n.left), even_height(n.right)
    if l < 0 or r < 0 or abs(l - r) > 1:
        return -1
    return 1 + max(l, r)

def evenly_grown(root):
    return even_height(root) >= 0
