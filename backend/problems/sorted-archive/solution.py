# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def within(n, lo, hi):
    """Whether every value below n lies strictly between lo and hi; None is no bound."""
    if n is None:
        return True
    if (lo is not None and n.val <= lo) or (hi is not None and n.val >= hi):
        return False
    return within(n.left, lo, n.val) and within(n.right, n.val, hi)

def in_order(root):
    return within(root, None, None)
