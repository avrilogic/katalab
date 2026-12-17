#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

struct stem {
	bool end;
	struct stem *next[26];
};

static void drop(struct stem *n) {
	if (n != NULL) {
		for (size_t i = 0; i < 26; i++) {
			drop(n->next[i]);
		}
		free(n);
	}
}

char *shorten(const char *const *stems, size_t stems_len, const char *sentence) {
	struct stem *root = calloc(1, sizeof *root);
	char *out = malloc(strlen(sentence) + 1);
	if (root == NULL || out == NULL) {
		abort();
	}
	for (size_t s = 0; s < stems_len; s++) {
		struct stem *n = root;
		for (const char *c = stems[s]; *c != '\0'; c++) {
			size_t k = (size_t)(*c - 'a');
			if (n->next[k] == NULL) {
				n->next[k] = calloc(1, sizeof *n);
				if (n->next[k] == NULL) {
					abort();
				}
			}
			n = n->next[k];
		}
		n->end = true;
	}
	size_t o = 0;
	const char *w = sentence;
	for (;;) {
		size_t len = strcspn(w, " ");
		size_t keep = len;
		const struct stem *n = root;
		for (size_t i = 0; i < len && n != NULL; i++) {
			n = n->next[(size_t)(w[i] - 'a')];
			if (n != NULL && n->end) {
				keep = i + 1;
				break;
			}
		}
		memcpy(out + o, w, keep);
		o += keep;
		if (w[len] == '\0') {
			break;
		}
		out[o++] = ' ';
		w += len + 1;
	}
	out[o] = '\0';
	drop(root);
	return out;
}
