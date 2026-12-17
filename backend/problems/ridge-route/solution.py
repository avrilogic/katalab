# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def best_route(root):
    best = root.val

    def gain(n):
        """The best score of a route that starts at n and goes down."""
        nonlocal best
        if n is None:
            return 0
        l, r = max(gain(n.left), 0), max(gain(n.right), 0)
        best = max(best, n.val + l + r)
        return n.val + max(l, r)

    gain(root)
    return best
