# The tree as KataLab hands it to you. Do not change it.
class TreeNode:
    def __init__(self, val=0, left=None, right=None):
        self.val = val
        self.left = left
        self.right = right

def same_tree(left, right):
    if left is None or right is None:
        return left is right
    return left.val == right.val and same_tree(left.left, right.left) and same_tree(left.right, right.right)
