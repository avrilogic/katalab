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

bool same_tree(struct TreeNode *left, struct TreeNode *right) {
	if (left == NULL || right == NULL) {
		return left == right;
	}
	return left->val == right->val && same_tree(left->left, right->left) && same_tree(left->right, right->right);
}
