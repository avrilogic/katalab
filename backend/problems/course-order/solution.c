#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool can_plan(int64_t n, size_t needs_rows, size_t needs_cols, int64_t needs[needs_rows][needs_cols]) {
	size_t count = (size_t)n;
	size_t *open = calloc(count + 1, sizeof *open);
	size_t *ready = malloc((count + 1) * sizeof *ready);
	if (open == NULL || ready == NULL) {
		abort();
	}
	for (size_t i = 0; i < needs_rows; i++) {
		open[needs[i][0]]++;
	}
	size_t top = 0, taken = 0;
	for (size_t i = 0; i < count; i++) {
		if (open[i] == 0) {
			ready[top++] = i;
		}
	}
	while (top > 0) {
		size_t w = ready[--top];
		taken++;
		for (size_t i = 0; i < needs_rows; i++) {
			if ((size_t)needs[i][1] == w && --open[needs[i][0]] == 0) {
				ready[top++] = (size_t)needs[i][0];
			}
		}
	}
	free(open);
	free(ready);
	return taken == count;
}
