#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static uint64_t mix(int64_t v) {
	uint64_t z = (uint64_t)v * UINT64_C(0x9E3779B97F4A7C15);
	return z ^ (z >> 29);
}

static bool contains(const int64_t *slots, const bool *used, size_t mask, int64_t v) {
	for (size_t i = (size_t)mix(v) & mask; used[i]; i = (i + 1) & mask) {
		if (slots[i] == v) {
			return true;
		}
	}
	return false;
}

int64_t longest_run(const int64_t *serials, size_t serials_len) {
	size_t size = 1;
	while (size < 2 * serials_len + 2) {
		size *= 2;
	}
	size_t mask = size - 1;
	int64_t *slots = malloc(size * sizeof *slots);
	bool *used = calloc(size, sizeof *used);
	if (slots == NULL || used == NULL) {
		abort();
	}
	for (size_t k = 0; k < serials_len; k++) {
		size_t i = (size_t)mix(serials[k]) & mask;
		while (used[i] && slots[i] != serials[k]) {
			i = (i + 1) & mask;
		}
		used[i] = true;
		slots[i] = serials[k];
	}
	int64_t best = 0;
	for (size_t k = 0; k < serials_len; k++) {
		int64_t x = serials[k];
		if (contains(slots, used, mask, x - 1)) {
			continue;
		}
		int64_t length = 1;
		while (contains(slots, used, mask, x + length)) {
			length++;
		}
		if (length > best) {
			best = length;
		}
	}
	free(slots);
	free(used);
	return best;
}
