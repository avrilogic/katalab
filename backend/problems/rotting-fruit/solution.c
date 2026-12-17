#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t minutes_to_mould(size_t tray_rows, size_t tray_cols, int64_t tray[tray_rows][tray_cols]) {
	size_t cells = tray_rows * tray_cols;
	int64_t *g = malloc((cells + 1) * sizeof *g);
	size_t *queue = malloc((cells + 1) * sizeof *queue);
	if (g == NULL || queue == NULL) {
		abort();
	}
	size_t head = 0, tail = 0;
	int64_t fresh = 0;
	for (size_t i = 0; i < cells; i++) {
		g[i] = tray[i / tray_cols][i % tray_cols];
		if (g[i] == 2) {
			queue[tail++] = i;
		} else if (g[i] == 1) {
			fresh++;
		}
	}
	int64_t minutes = 0;
	while (head < tail && fresh > 0) {
		minutes++;
		size_t end = tail;
		for (; head < end; head++) {
			size_t p = queue[head], r = p / tray_cols, c = p % tray_cols;
			size_t next[4], k = 0;
			if (r + 1 < tray_rows) {
				next[k++] = p + tray_cols;
			}
			if (r > 0) {
				next[k++] = p - tray_cols;
			}
			if (c + 1 < tray_cols) {
				next[k++] = p + 1;
			}
			if (c > 0) {
				next[k++] = p - 1;
			}
			for (size_t i = 0; i < k; i++) {
				if (g[next[i]] == 1) {
					g[next[i]] = 2;
					fresh--;
					queue[tail++] = next[i];
				}
			}
		}
	}
	free(g);
	free(queue);
	return fresh > 0 ? -1 : minutes;
}
