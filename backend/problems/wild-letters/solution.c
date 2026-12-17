#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct node {
	bool end;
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

static bool fits(const struct node *n, const char *p) {
	if (n == NULL) {
		return false;
	}
	if (*p == '\0') {
		return n->end;
	}
	if (*p != '.') {
		return fits(n->next[*p - 'a'], p + 1);
	}
	for (size_t i = 0; i < 26; i++) {
		if (fits(n->next[i], p + 1)) {
			return true;
		}
	}
	return false;
}

int64_t *pattern_hits(const char *const *words, size_t words_len, const char *const *patterns, size_t patterns_len,
                      size_t *out_len) {
	struct node *root = calloc(1, sizeof *root);
	int64_t *out = malloc((patterns_len + 1) * sizeof *out);
	if (root == NULL || out == NULL) {
		abort();
	}
	for (size_t w = 0; w < words_len; w++) {
		struct node *n = root;
		for (const char *c = words[w]; *c != '\0'; c++) {
			struct node **slot = &n->next[*c - 'a'];
			if (*slot == NULL && (*slot = calloc(1, sizeof **slot)) == NULL) {
				abort();
			}
			n = *slot;
		}
		n->end = true;
	}
	for (size_t p = 0; p < patterns_len; p++) {
		out[p] = fits(root, patterns[p]);
	}
	drop(root);
	*out_len = patterns_len;
	return out;
}
