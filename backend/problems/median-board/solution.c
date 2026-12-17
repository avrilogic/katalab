#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* A min-heap; the lower half is kept with its values negated. */
struct heap {
	int64_t *v;
	size_t n;
};

static void push(struct heap *h, int64_t x) {
	size_t c = h->n++;
	h->v[c] = x;
	while (c > 0 && h->v[(c - 1) / 2] > h->v[c]) {
		int64_t t = h->v[c];
		h->v[c] = h->v[(c - 1) / 2];
		h->v[(c - 1) / 2] = t;
		c = (c - 1) / 2;
	}
}

static int64_t pop(struct heap *h) {
	int64_t top = h->v[0];
	h->v[0] = h->v[--h->n];
	for (size_t c = 0;;) {
		size_t l = 2 * c + 1, r = l + 1, m = c;
		if (l < h->n && h->v[l] < h->v[m]) {
			m = l;
		}
		if (r < h->n && h->v[r] < h->v[m]) {
			m = r;
		}
		if (m == c) {
			break;
		}
		int64_t t = h->v[c];
		h->v[c] = h->v[m];
		h->v[m] = t;
		c = m;
	}
	return top;
}

int64_t median_total(const int64_t *guesses, size_t guesses_len) {
	struct heap low = {malloc((guesses_len + 1) * sizeof(int64_t)), 0};
	struct heap high = {malloc((guesses_len + 1) * sizeof(int64_t)), 0};
	if (low.v == NULL || high.v == NULL) {
		abort();
	}
	int64_t total = 0;
	for (size_t i = 0; i < guesses_len; i++) {
		int64_t g = guesses[i];
		if (low.n == 0 || g <= -low.v[0]) {
			push(&low, -g);
		} else {
			push(&high, g);
		}
		if (low.n > high.n + 1) {
			push(&high, -pop(&low));
		} else if (high.n > low.n) {
			push(&low, -pop(&high));
		}
		total += -low.v[0];
	}
	free(low.v);
	free(high.v);
	return total;
}
