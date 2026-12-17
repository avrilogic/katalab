#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Dijkstra without a heap: O(V²), fine for 1,000 boxes. */
int64_t slowest_signal(int64_t n, size_t wires_rows, size_t wires_cols, int64_t wires[wires_rows][wires_cols], int64_t start) {
	size_t boxes = (size_t)n;
	int64_t *best = malloc(boxes * sizeof *best);
	bool *done = calloc(boxes, sizeof *done);
	if (best == NULL || done == NULL) {
		abort();
	}
	for (size_t i = 0; i < boxes; i++) {
		best[i] = -1;
	}
	best[start] = 0;
	int64_t slowest = 0;
	for (size_t round = 0; round < boxes; round++) {
		size_t u = boxes;
		for (size_t i = 0; i < boxes; i++) {
			if (!done[i] && best[i] >= 0 && (u == boxes || best[i] < best[u])) {
				u = i;
			}
		}
		if (u == boxes) {
			slowest = -1;
			break;
		}
		done[u] = true;
		if (best[u] > slowest) {
			slowest = best[u];
		}
		for (size_t w = 0; w < wires_rows; w++) {
			if ((size_t)wires[w][0] == u) {
				size_t v = (size_t)wires[w][1];
				int64_t t = best[u] + wires[w][2];
				if (!done[v] && (best[v] < 0 || t < best[v])) {
					best[v] = t;
				}
			}
		}
	}
	free(best);
	free(done);
	return slowest;
}
