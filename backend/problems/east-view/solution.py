# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def east_view(root):
    seen, level = [], [root] if root else []
    while level:
        seen.append(level[-1].val)
        level = [c for n in level for c in (n.left, n.right) if c]
    return seen
