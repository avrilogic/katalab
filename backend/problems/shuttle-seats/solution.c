#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* An event is {marker, change}; at equal markers the leaving come first. */
static int by_marker(const void *a, const void *b) {
	const int64_t *x = a, *y = b;
	if (x[0] != y[0]) {
		return (x[0] > y[0]) - (x[0] < y[0]);
	}
	return (x[1] > y[1]) - (x[1] < y[1]);
}

bool seats_enough(int64_t capacity, const int64_t *groups, size_t groups_len, const int64_t *boards, size_t boards_len,
				  const int64_t *rides, size_t rides_len) {
	(void)boards_len;
	(void)rides_len;
	int64_t (*events)[2] = malloc((2 * groups_len + 1) * sizeof *events);
	if (events == NULL) {
		abort();
	}
	for (size_t i = 0; i < groups_len; i++) {
		events[2 * i][0] = boards[i];
		events[2 * i][1] = groups[i];
		events[2 * i + 1][0] = boards[i] + rides[i];
		events[2 * i + 1][1] = -groups[i];
	}
	qsort(events, 2 * groups_len, sizeof *events, by_marker);
	int64_t load = 0;
	bool enough = true;
	for (size_t i = 0; i < 2 * groups_len && enough; i++) {
		load += events[i][1];
		enough = load <= capacity;
	}
	free(events);
	return enough;
}
