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

/* The best score of a route that starts at n and goes down; keeps the best bend. */
static int64_t gain(const struct TreeNode *n, int64_t *best) {
	if (n == NULL) {
		return 0;
	}
	int64_t l = gain(n->left, best), r = gain(n->right, best);
	l = l > 0 ? l : 0;
	r = r > 0 ? r : 0;
	if (n->val + l + r > *best) {
		*best = n->val + l + r;
	}
	return n->val + (l > r ? l : r);
}

int64_t best_route(struct TreeNode *root) {
	int64_t best = root->val;
	gain(root, &best);
	return best;
}
