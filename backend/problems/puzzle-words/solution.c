#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

struct hunt {
	const char *const *grid;
	size_t rows, cols;
	size_t (*next)[26]; /* trie; 0 is the root and means "no child" */
	bool *reached;      /* the prefix of this node occurs in the grid */
	bool *used;         /* squares on the current path */
};

static void walk(struct hunt *h, size_t r, size_t c, size_t node) {
	if (r >= h->rows || c >= h->cols || h->used[r * h->cols + c]) {
		return;
	}
	size_t child = h->next[node][h->grid[r][c] - 'a'];
	if (child == 0) {
		return;
	}
	h->reached[child] = true;
	h->used[r * h->cols + c] = true;
	walk(h, r + 1, c, child);
	walk(h, r - 1, c, child); /* wraps around and is then out of the grid */
	walk(h, r, c + 1, child);
	walk(h, r, c - 1, child);
	h->used[r * h->cols + c] = false;
}

int64_t *found_words(const char *const *grid, size_t grid_len, const char *const *words, size_t words_len,
                     size_t *out_len) {
	size_t total = 1;
	for (size_t i = 0; i < words_len; i++) {
		total += strlen(words[i]);
	}
	struct hunt h = {grid, grid_len, grid_len > 0 ? strlen(grid[0]) : 0, NULL, NULL, NULL};
	h.next = calloc(total, sizeof *h.next);
	h.reached = calloc(total, sizeof *h.reached);
	h.used = calloc(h.rows * h.cols + 1, sizeof *h.used);
	size_t *ends = malloc((words_len + 1) * sizeof *ends);
	int64_t *out = malloc((words_len + 1) * sizeof *out);
	if (h.next == NULL || h.reached == NULL || h.used == NULL || ends == NULL || out == NULL) {
		abort();
	}
	size_t nodes = 1;
	for (size_t i = 0; i < words_len; i++) {
		size_t n = 0;
		for (const char *p = words[i]; *p != '\0'; p++) {
			size_t *slot = &h.next[n][*p - 'a'];
			if (*slot == 0) {
				*slot = nodes++;
			}
			n = *slot;
		}
		ends[i] = n;
	}
	for (size_t r = 0; r < h.rows; r++) {
		for (size_t c = 0; c < h.cols; c++) {
			walk(&h, r, c, 0);
		}
	}
	*out_len = 0;
	for (size_t i = 0; i < words_len; i++) {
		if (ends[i] != 0 && h.reached[ends[i]]) {
			out[(*out_len)++] = (int64_t)i;
		}
	}
	free(h.next);
	free(h.reached);
	free(h.used);
	free(ends);
	return out;
}
