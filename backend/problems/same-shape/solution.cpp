#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

bool same_tree(TreeNode *left, TreeNode *right) {
	if (left == nullptr || right == nullptr) {
		return left == right;
	}
	return left->val == right->val && same_tree(left->left, right->left) && same_tree(left->right, right->right);
}
