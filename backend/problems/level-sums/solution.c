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

static void add(struct TreeNode *n, size_t depth, int64_t *sums, size_t *levels) {
	if (n == NULL) {
		return;
	}
	sums[depth] += n->val;
	if (depth + 1 > *levels) {
		*levels = depth + 1;
	}
	add(n->left, depth + 1, sums, levels);
	add(n->right, depth + 1, sums, levels);
}

int64_t *level_totals(struct TreeNode *root, size_t *out_len) {
	int64_t *sums = calloc(64, sizeof *sums);
	if (sums == NULL) {
		abort();
	}
	*out_len = 0;
	add(root, 0, sums, out_len);
	return sums;
}
