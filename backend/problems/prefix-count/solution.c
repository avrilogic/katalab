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

int64_t *count_prefixes(const char *const *words, size_t words_len, const char *const *prefixes, size_t prefixes_len,
                        size_t *out_len) {
	struct node *root = calloc(1, sizeof *root);
	int64_t *out = malloc((prefixes_len + 1) * sizeof *out);
	if (root == NULL || out == NULL) {
		abort();
	}
	for (size_t w = 0; w < words_len; w++) {
		struct node *n = root;
		for (const char *c = words[w]; *c != '\0'; c++) {
			size_t k = (size_t)(*c - 'a');
			if (n->next[k] == NULL) {
				n->next[k] = calloc(1, sizeof *n);
				if (n->next[k] == NULL) {
					abort();
				}
			}
			n = n->next[k];
			n->count++;
		}
	}
	for (size_t p = 0; p < prefixes_len; p++) {
		const struct node *n = root;
		for (const char *c = prefixes[p]; *c != '\0' && n != NULL; c++) {
			n = n->next[(size_t)(*c - 'a')];
		}
		out[p] = prefixes[p][0] == '\0' ? (int64_t)words_len : n == NULL ? 0 : n->count;
	}
	drop(root);
	*out_len = prefixes_len;
	return out;
}
