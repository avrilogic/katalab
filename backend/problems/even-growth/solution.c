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

/* The height of n, or -1 if some fork below is uneven. */
static int64_t even_height(const struct TreeNode *n) {
	if (n == NULL) {
		return 0;
	}
	int64_t l = even_height(n->left), r = even_height(n->right);
	if (l < 0 || r < 0 || l - r > 1 || r - l > 1) {
		return -1;
	}
	return 1 + (l > r ? l : r);
}

bool evenly_grown(struct TreeNode *root) {
	return even_height(root) >= 0;
}
