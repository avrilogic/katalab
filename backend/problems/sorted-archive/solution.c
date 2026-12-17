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

/* Whether every value below n lies strictly between lo and hi; NULL is no bound. */
static bool within(const struct TreeNode *n, const int64_t *lo, const int64_t *hi) {
	if (n == NULL) {
		return true;
	}
	if ((lo != NULL && n->val <= *lo) || (hi != NULL && n->val >= *hi)) {
		return false;
	}
	return within(n->left, lo, &n->val) && within(n->right, &n->val, hi);
}

bool in_order(struct TreeNode *root) {
	return within(root, NULL, NULL);
}
