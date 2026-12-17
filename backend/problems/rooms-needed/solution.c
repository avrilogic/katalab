#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Minutes are 0 to 1440: count starts and ends per minute. */
int64_t rooms_needed(size_t bookings_rows, size_t bookings_cols, int64_t bookings[bookings_rows][bookings_cols]) {
	int64_t change[1442] = {0};
	for (size_t i = 0; i < bookings_rows; i++) {
		change[bookings[i][0]]++;
		change[bookings[i][1]]--;
	}
	int64_t best = 0, running = 0;
	for (size_t m = 0; m < 1442; m++) {
		running += change[m];
		if (running > best) {
			best = running;
		}
	}
	return best;
}
