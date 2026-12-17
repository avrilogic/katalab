#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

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

int64_t kth_loudest(const int64_t *levels, size_t levels_len, int64_t k) {
	size_t size = (size_t)k, n = 0;
	int64_t *h = malloc(size * sizeof *h);
	if (h == NULL) {
		abort();
	}
	for (size_t i = 0; i < levels_len; i++) {
		if (n < size) {
			size_t c = n++;
			h[c] = levels[i];
			while (c > 0 && h[(c - 1) / 2] > h[c]) {
				int64_t t = h[c];
				h[c] = h[(c - 1) / 2];
				h[(c - 1) / 2] = t;
				c = (c - 1) / 2;
			}
		} else if (levels[i] > h[0]) {
			h[0] = levels[i];
			sift_down(h, n, 0);
		}
	}
	int64_t top = h[0];
	free(h);
	return top;
}
