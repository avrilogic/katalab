#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

#include <algorithm>

long long tree_height(TreeNode *root) {
	if (root == nullptr) {
		return 0;
	}
	return 1 + std::max(tree_height(root->left), tree_height(root->right));
}
