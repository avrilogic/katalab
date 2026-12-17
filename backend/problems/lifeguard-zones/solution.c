#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

/* A zone is {start, width}; the heap keeps {width, end}, narrowest on top. */
static int by_first(const void *a, const void *b) {
	const int64_t *x = a, *y = b;
	return (x[0] > y[0]) - (x[0] < y[0]);
}

static int ascending(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

static void swap(int64_t (*h)[2], size_t i, size_t j) {
	int64_t w = h[i][0], e = h[i][1];
	h[i][0] = h[j][0];
	h[i][1] = h[j][1];
	h[j][0] = w;
	h[j][1] = e;
}

static void push(int64_t (*h)[2], size_t *n, int64_t width, int64_t end) {
	size_t c = (*n)++;
	h[c][0] = width;
	h[c][1] = end;
	while (c > 0 && h[(c - 1) / 2][0] > h[c][0]) {
		swap(h, c, (c - 1) / 2);
		c = (c - 1) / 2;
	}
}

static void pop(int64_t (*h)[2], size_t *n) {
	swap(h, 0, --*n);
	for (size_t i = 0;;) {
		size_t l = 2 * i + 1, r = l + 1, m = i;
		if (l < *n && h[l][0] < h[m][0]) {
			m = l;
		}
		if (r < *n && h[r][0] < h[m][0]) {
			m = r;
		}
		if (m == i) {
			return;
		}
		swap(h, i, m);
		i = m;
	}
}

int64_t narrowest_total(const int64_t *starts, size_t starts_len, const int64_t *widths, size_t widths_len,
						const int64_t *swimmers, size_t swimmers_len) {
	(void)widths_len;
	int64_t (*zones)[2] = malloc((starts_len + 1) * sizeof *zones);
	int64_t (*heap)[2] = malloc((starts_len + 1) * sizeof *heap);
	int64_t *order = malloc((swimmers_len + 1) * sizeof *order);
	if (zones == NULL || heap == NULL || order == NULL) {
		abort();
	}
	for (size_t i = 0; i < starts_len; i++) {
		zones[i][0] = starts[i];
		zones[i][1] = widths[i];
	}
	qsort(zones, starts_len, sizeof *zones, by_first);
	if (swimmers_len > 0) {
		memcpy(order, swimmers, swimmers_len * sizeof *order);
	}
	qsort(order, swimmers_len, sizeof *order, ascending);
	size_t i = 0, n = 0;
	int64_t total = 0;
	for (size_t k = 0; k < swimmers_len; k++) {
		int64_t q = order[k];
		for (; i < starts_len && zones[i][0] <= q; i++) {
			push(heap, &n, zones[i][1], zones[i][0] + zones[i][1] - 1);
		}
		while (n > 0 && heap[0][1] < q) {
			pop(heap, &n);
		}
		total += n > 0 ? heap[0][0] : -1;
	}
	free(zones);
	free(heap);
	free(order);
	return total;
}
