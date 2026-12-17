#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

#include <optional>

// Whether every value below n lies strictly between lo and hi.
static bool within(const TreeNode *n, std::optional<long long> lo, std::optional<long long> hi) {
	if (n == nullptr) {
		return true;
	}
	if ((lo && n->val <= *lo) || (hi && n->val >= *hi)) {
		return false;
	}
	return within(n->left, lo, n->val) && within(n->right, n->val, hi);
}

bool in_order(TreeNode *root) {
	return within(root, std::nullopt, std::nullopt);
}
