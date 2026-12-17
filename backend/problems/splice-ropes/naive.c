#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t splice_cost(const int64_t *ropes, size_t ropes_len) {
	size_t n = ropes_len;
	int64_t *piece = malloc((n + 1) * sizeof *piece);
	if (piece == NULL) {
		abort();
	}
	if (n > 0) {
		memcpy(piece, ropes, n * sizeof *piece);
	}
	int64_t cost = 0;
	while (n > 1) {
		size_t a = 0;
		for (size_t i = 1; i < n; i++) {
			if (piece[i] < piece[a]) {
				a = i;
			}
		}
		int64_t first = piece[a];
		piece[a] = piece[--n];
		size_t b = 0;
		for (size_t i = 1; i < n; i++) {
			if (piece[i] < piece[b]) {
				b = i;
			}
		}
		piece[b] += first;
		cost += piece[b];
	}
	free(piece);
	return cost;
}
