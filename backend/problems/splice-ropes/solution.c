#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static void sift_down(int64_t *h, size_t n, size_t i) {
	for (;;) {
		size_t l = 2 * i + 1, r = l + 1, m = i;
		if (l < n && h[l] < h[m]) {
			m = l;
		}
		if (r < n && h[r] < h[m]) {
			m = r;
		}
		if (m == i) {
			return;
		}
		int64_t t = h[i];
		h[i] = h[m];
		h[m] = t;
		i = m;
	}
}

int64_t splice_cost(const int64_t *ropes, size_t ropes_len) {
	size_t n = ropes_len;
	int64_t *h = malloc((n + 1) * sizeof *h); /* min-heap of the pieces */
	if (h == NULL) {
		abort();
	}
	if (n > 0) {
		memcpy(h, ropes, n * sizeof *h);
	}
	for (size_t i = n / 2; i-- > 0;) {
		sift_down(h, n, i);
	}
	int64_t cost = 0;
	while (n > 1) {
		int64_t a = h[0];
		h[0] = h[--n];
		sift_down(h, n, 0);
		h[0] += a; /* the second shortest becomes the new piece */
		cost += h[0];
		sift_down(h, n, 0);
	}
	free(h);
	return cost;
}
