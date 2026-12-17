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

int64_t *level_totals(struct TreeNode *root, size_t *out_len) {
	/* Your code here. */
	(void)root;
	*out_len = 0;
	return NULL;
}
