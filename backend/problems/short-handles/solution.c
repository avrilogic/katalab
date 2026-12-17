#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct node {
	int64_t count;
	struct node *next[26];
};

static void drop(struct node *n) {
	if (n == NULL) {
		return;
	}
	for (size_t i = 0; i < 26; i++) {
		drop(n->next[i]);
	}
	free(n);
}

int64_t *mention_lengths(const char *const *names, size_t names_len, size_t *out_len) {
	struct node *root = calloc(1, sizeof *root);
	int64_t *out = malloc((names_len + 1) * sizeof *out);
	if (root == NULL || out == NULL) {
		abort();
	}
	for (size_t i = 0; i < names_len; i++) {
		struct node *n = root;
		for (const char *c = names[i]; *c != '\0'; c++) {
			struct node **slot = &n->next[*c - 'a'];
			if (*slot == NULL && (*slot = calloc(1, sizeof **slot)) == NULL) {
				abort();
			}
			n = *slot;
			n->count++;
		}
	}
	for (size_t i = 0; i < names_len; i++) {
		const struct node *n = root;
		int64_t length = 0;
		for (const char *c = names[i]; *c != '\0'; c++) {
			n = n->next[*c - 'a'];
			length++;
			if (n->count == 1) {
				break;
			}
		}
		out[i] = length;
	}
	drop(root);
	*out_len = names_len;
	return out;
}
