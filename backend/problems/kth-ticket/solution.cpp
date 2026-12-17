#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

long long kth_ticket(TreeNode *root, long long k) {
	std::vector<const TreeNode *> stack;
	const TreeNode *n = root;
	while (n != nullptr || !stack.empty()) {
		for (; n != nullptr; n = n->left) {
			stack.push_back(n);
		}
		n = stack.back();
		stack.pop_back();
		if (--k == 0) {
			return n->val;
		}
		n = n->right;
	}
	return 0;
}
