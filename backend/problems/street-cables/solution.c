#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t distance(const int64_t *a, const int64_t *b) {
	int64_t dx = a[0] - b[0], dy = a[1] - b[1];
	return (dx < 0 ? -dx : dx) + (dy < 0 ? -dy : dy);
}

int64_t cable_length(size_t posts_rows, size_t posts_cols, int64_t posts[posts_rows][posts_cols]) {
	size_t n = posts_rows;
	if (n == 0) {
		return 0;
	}
	bool *inside = calloc(n, sizeof *inside);
	int64_t *dist = malloc(n * sizeof *dist);
	if (inside == NULL || dist == NULL) {
		abort();
	}
	for (size_t i = 0; i < n; i++) {
		dist[i] = INT64_MAX;
	}
	dist[0] = 0;
	int64_t total = 0;
	for (size_t round = 0; round < n; round++) {
		size_t u = n;
		for (size_t i = 0; i < n; i++) {
			if (!inside[i] && (u == n || dist[i] < dist[u])) {
				u = i;
			}
		}
		inside[u] = true;
		total += dist[u];
		for (size_t v = 0; v < n; v++) {
			int64_t d = distance(posts[u], posts[v]);
			if (!inside[v] && d < dist[v]) {
				dist[v] = d;
			}
		}
	}
	free(inside);
	free(dist);
	return total;
}
