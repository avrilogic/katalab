#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t smallest_load(const int64_t *crates, size_t crates_len, int64_t days) {
	int64_t limit = 0;
	for (size_t i = 0; i < crates_len; i++) {
		if (crates[i] > limit) {
			limit = crates[i];
		}
	}
	for (;; limit++) {
		int64_t count = 1, load = 0;
		for (size_t i = 0; i < crates_len; i++) {
			if (load + crates[i] > limit) {
				count++;
				load = 0;
			}
			load += crates[i];
		}
		if (count <= days) {
			return limit;
		}
	}
}
