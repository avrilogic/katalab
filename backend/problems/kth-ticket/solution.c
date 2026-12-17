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

int64_t kth_ticket(struct TreeNode *root, int64_t k) {
	const struct TreeNode *stack[64];
	size_t top = 0;
	const struct TreeNode *n = root;
	for (;;) {
		for (; n != NULL; n = n->left) {
			stack[top++] = n;
		}
		if (top == 0) {
			return 0;
		}
		n = stack[--top];
		if (--k == 0) {
			return n->val;
		}
		n = n->right;
	}
}
