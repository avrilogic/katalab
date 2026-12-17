#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

#include <algorithm>

// The best score of a route that starts at n and goes down; keeps the best bend.
static long long gain(const TreeNode *n, long long &best) {
	if (n == nullptr) {
		return 0;
	}
	long long l = std::max(gain(n->left, best), 0LL), r = std::max(gain(n->right, best), 0LL);
	best = std::max(best, n->val + l + r);
	return n->val + std::max(l, r);
}

long long best_route(TreeNode *root) {
	long long best = root->val;
	gain(root, best);
	return best;
}
