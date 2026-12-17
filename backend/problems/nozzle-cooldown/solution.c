#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int most_first(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (y > x) - (y < x);
}

int64_t fewest_slots(const char *jobs, int64_t gap) {
	int64_t left[26] = {0};
	for (const char *j = jobs; *j != '\0'; j++) {
		left[*j - 'A']++;
	}
	/* With only 26 filaments, sorting the counts each round does the heap's job. */
	int64_t slots = 0;
	for (;;) {
		qsort(left, 26, sizeof *left, most_first);
		if (left[0] == 0) {
			return slots;
		}
		int64_t printed = 0;
		for (size_t i = 0; i < 26 && printed <= gap && left[i] > 0; i++) {
			left[i]--;
			printed++;
		}
		bool more = false;
		for (size_t i = 0; i < 26; i++) {
			more = more || left[i] > 0;
		}
		slots += more ? gap + 1 : printed;
	}
}
