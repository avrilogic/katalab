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

/* Right child first: the first node met at a depth is the one seen. */
static void look(const struct TreeNode *n, size_t depth, int64_t *seen, size_t *levels) {
	if (n == NULL) {
		return;
	}
	if (depth == *levels) {
		seen[(*levels)++] = n->val;
	}
	look(n->right, depth + 1, seen, levels);
	look(n->left, depth + 1, seen, levels);
}

int64_t *east_view(struct TreeNode *root, size_t *out_len) {
	int64_t *seen = malloc(64 * sizeof *seen);
	if (seen == NULL) {
		abort();
	}
	*out_len = 0;
	look(root, 0, seen, out_len);
	return seen;
}
