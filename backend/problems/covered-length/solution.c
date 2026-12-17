#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int by_start(const void *a, const void *b) {
	const int64_t *x = a, *y = b;
	return (x[0] > y[0]) - (x[0] < y[0]);
}

int64_t painted_length(size_t strokes_rows, size_t strokes_cols, int64_t strokes[strokes_rows][strokes_cols]) {
	int64_t (*copy)[2] = malloc((strokes_rows + 1) * sizeof *copy);
	if (copy == NULL) {
		abort();
	}
	for (size_t i = 0; i < strokes_rows; i++) {
		copy[i][0] = strokes[i][0];
		copy[i][1] = strokes[i][1];
	}
	qsort(copy, strokes_rows, sizeof *copy, by_start);
	int64_t total = 0, end = INT64_MIN;
	for (size_t i = 0; i < strokes_rows; i++) {
		if (copy[i][0] > end) {
			total += copy[i][1] - copy[i][0];
			end = copy[i][1];
		} else if (copy[i][1] > end) {
			total += copy[i][1] - end;
			end = copy[i][1];
		}
	}
	free(copy);
	return total;
}
