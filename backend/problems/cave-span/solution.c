#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* The tree as KataLab hands it to you. Do not change it. */
struct TreeNode {
	int64_t val;
	struct TreeNode *left;
	struct TreeNode *right;
};

/* Returns the height of n and keeps the longest walk through any chamber. */
static int64_t height(const struct TreeNode *n, int64_t *best) {
	if (n == NULL) {
		return 0;
	}
	int64_t l = height(n->left, best), r = height(n->right, best);
	if (l + r > *best) {
		*best = l + r;
	}
	return 1 + (l > r ? l : r);
}

int64_t longest_walk(struct TreeNode *root) {
	int64_t best = 0;
	height(root, &best);
	return best;
}
