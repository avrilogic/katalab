#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int by_end(const void *a, const void *b) {
	const int64_t *x = a, *y = b;
	return (x[1] > y[1]) - (x[1] < y[1]);
}

int64_t fewest_cancellations(size_t bookings_rows, size_t bookings_cols, int64_t bookings[bookings_rows][bookings_cols]) {
	int64_t (*copy)[2] = malloc((bookings_rows + 1) * sizeof *copy);
	if (copy == NULL) {
		abort();
	}
	for (size_t i = 0; i < bookings_rows; i++) {
		copy[i][0] = bookings[i][0];
		copy[i][1] = bookings[i][1];
	}
	qsort(copy, bookings_rows, sizeof *copy, by_end);
	int64_t kept = 0, end = INT64_MIN;
	for (size_t i = 0; i < bookings_rows; i++) {
		if (copy[i][0] >= end) {
			kept++;
			end = copy[i][1];
		}
	}
	free(copy);
	return (int64_t)bookings_rows - kept;
}
