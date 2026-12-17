#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t days_needed(const int64_t *crates, size_t crates_len, int64_t limit) {
	int64_t count = 1, load = 0;
	for (size_t i = 0; i < crates_len; i++) {
		if (load + crates[i] > limit) {
			count++;
			load = 0;
		}
		load += crates[i];
	}
	return count;
}

int64_t smallest_load(const int64_t *crates, size_t crates_len, int64_t days) {
	int64_t lo = 0, hi = 0;
	for (size_t i = 0; i < crates_len; i++) {
		if (crates[i] > lo) {
			lo = crates[i];
		}
		hi += crates[i];
	}
	while (lo < hi) {
		int64_t mid = lo + (hi - lo) / 2;
		if (days_needed(crates, crates_len, mid) <= days) {
			hi = mid;
		} else {
			lo = mid + 1;
		}
	}
	return lo;
}
