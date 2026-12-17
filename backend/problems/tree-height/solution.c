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

int64_t tree_height(struct TreeNode *root) {
	if (root == NULL) {
		return 0;
	}
	int64_t l = tree_height(root->left), r = tree_height(root->right);
	return 1 + (l > r ? l : r);
}
