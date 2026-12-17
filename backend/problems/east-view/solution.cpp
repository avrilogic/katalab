#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

std::vector<long long> east_view(TreeNode *root) {
	std::vector<long long> seen;
	std::vector<TreeNode *> level;
	if (root != nullptr) {
		level.push_back(root);
	}
	while (!level.empty()) {
		seen.push_back(level.back()->val);
		std::vector<TreeNode *> next;
		for (TreeNode *n : level) {
			for (TreeNode *c : {n->left, n->right}) {
				if (c != nullptr) {
					next.push_back(c);
				}
			}
		}
		level = std::move(next);
	}
	return seen;
}
