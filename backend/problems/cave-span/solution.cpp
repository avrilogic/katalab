#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

#include <algorithm>

// Returns the height of n and keeps the longest walk through any chamber.
static long long height(const TreeNode *n, long long &best) {
	if (n == nullptr) {
		return 0;
	}
	long long l = height(n->left, best), r = height(n->right, best);
	best = std::max(best, l + r);
	return 1 + std::max(l, r);
}

long long longest_walk(TreeNode *root) {
	long long best = 0;
	height(root, best);
	return best;
}
