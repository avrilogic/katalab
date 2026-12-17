#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

#include <algorithm>
#include <cstdlib>

// The height of n, or -1 if some fork below is uneven.
static long long even_height(const TreeNode *n) {
	if (n == nullptr) {
		return 0;
	}
	long long l = even_height(n->left), r = even_height(n->right);
	if (l < 0 || r < 0 || std::llabs(l - r) > 1) {
		return -1;
	}
	return 1 + std::max(l, r);
}

bool evenly_grown(TreeNode *root) {
	return even_height(root) >= 0;
}
