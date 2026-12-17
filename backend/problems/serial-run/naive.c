#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static bool contains(const int64_t *serials, size_t serials_len, int64_t v) {
	for (size_t i = 0; i < serials_len; i++) {
		if (serials[i] == v) {
			return true;
		}
	}
	return false;
}

int64_t longest_run(const int64_t *serials, size_t serials_len) {
	int64_t best = 0;
	for (size_t k = 0; k < serials_len; k++) {
		int64_t length = 1;
		while (contains(serials, serials_len, serials[k] + length)) {
			length++;
		}
		if (length > best) {
			best = length;
		}
	}
	return best;
}
