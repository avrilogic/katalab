#include <string>
#include <vector>

// The tree as KataLab hands it to you. Do not change it.
struct TreeNode {
	long long val;
	TreeNode *left;
	TreeNode *right;
};

static void add(const TreeNode *n, std::size_t depth, std::vector<long long> &sums) {
	if (n == nullptr) {
		return;
	}
	if (depth == sums.size()) {
		sums.push_back(0);
	}
	sums[depth] += n->val;
	add(n->left, depth + 1, sums);
	add(n->right, depth + 1, sums);
}

std::vector<long long> level_totals(TreeNode *root) {
	std::vector<long long> sums;
	add(root, 0, sums);
	return sums;
}
