#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static size_t root(size_t *p, size_t x) {
	while (p[x] != x) {
		p[x] = p[p[x]];
		x = p[x];
	}
	return x;
}

static int64_t (*cmp_rows)[3];

static int by_cost(const void *a, const void *b) {
	int64_t x = cmp_rows[*(const size_t *)a][2], y = cmp_rows[*(const size_t *)b][2];
	return (x > y) - (x < y);
}

int64_t cheapest_network(int64_t n, size_t cables_rows, size_t cables_cols, int64_t cables[cables_rows][cables_cols]) {
	size_t *parent = malloc(((size_t)n + 1) * sizeof *parent);
	size_t *order = malloc((cables_rows + 1) * sizeof *order);
	int64_t (*rows)[3] = malloc((cables_rows + 1) * sizeof *rows);
	if (parent == NULL || order == NULL || rows == NULL) {
		abort();
	}
	for (size_t i = 0; i < (size_t)n; i++) {
		parent[i] = i;
	}
	for (size_t i = 0; i < cables_rows; i++) {
		order[i] = i;
		for (size_t k = 0; k < 3 && k < cables_cols; k++) {
			rows[i][k] = cables[i][k];
		}
	}
	cmp_rows = rows;
	qsort(order, cables_rows, sizeof *order, by_cost);
	int64_t total = 0, links = 0;
	for (size_t i = 0; i < cables_rows; i++) {
		const int64_t *c = rows[order[i]];
		size_t ra = root(parent, (size_t)c[0]), rb = root(parent, (size_t)c[1]);
		if (ra != rb) {
			parent[ra] = rb;
			total += c[2];
			links++;
		}
	}
	free(parent);
	free(order);
	free(rows);
	return links == n - 1 ? total : -1;
}
