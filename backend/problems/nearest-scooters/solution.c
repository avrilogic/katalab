#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct pick {
	int64_t dist;
	int64_t id;
};

static bool worse(struct pick a, struct pick b) {
	return a.dist > b.dist || (a.dist == b.dist && a.id > b.id);
}

static void swap(struct pick *h, size_t a, size_t b) {
	struct pick t = h[a];
	h[a] = h[b];
	h[b] = t;
}

static int by_id(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

int64_t *nearest_scooters(const int64_t *xs, size_t xs_len, const int64_t *ys, size_t ys_len, int64_t k,
                          size_t *out_len) {
	(void)ys_len;
	size_t size = (size_t)k, n = 0;
	struct pick *h = malloc((size + 1) * sizeof *h); /* max-heap: the worst pick on top */
	int64_t *out = malloc((size + 1) * sizeof *out);
	if (h == NULL || out == NULL) {
		abort();
	}
	for (size_t i = 0; i < xs_len; i++) {
		struct pick p = {xs[i] * xs[i] + ys[i] * ys[i], (int64_t)i};
		if (n < size) {
			size_t c = n++;
			h[c] = p;
			while (c > 0 && worse(h[c], h[(c - 1) / 2])) {
				swap(h, c, (c - 1) / 2);
				c = (c - 1) / 2;
			}
		} else if (worse(h[0], p)) {
			h[0] = p;
			for (size_t c = 0;;) {
				size_t l = 2 * c + 1, r = l + 1, m = c;
				if (l < n && worse(h[l], h[m])) {
					m = l;
				}
				if (r < n && worse(h[r], h[m])) {
					m = r;
				}
				if (m == c) {
					break;
				}
				swap(h, c, m);
				c = m;
			}
		}
	}
	for (size_t i = 0; i < n; i++) {
		out[i] = h[i].id;
	}
	qsort(out, n, sizeof *out, by_id);
	free(h);
	*out_len = n;
	return out;
}
