# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def level_totals(root):
    out, level = [], [root] if root else []
    while level:
        out.append(sum(n.val for n in level))
        level = [c for n in level for c in (n.left, n.right) if c]
    return out
