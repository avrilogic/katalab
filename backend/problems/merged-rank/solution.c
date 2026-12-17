#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t kth_fastest(const int64_t *first, size_t first_len, const int64_t *second, size_t second_len, int64_t k) {
	size_t want = (size_t)k;
	size_t lo = want > second_len ? want - second_len : 0;
	size_t hi = want < first_len ? want : first_len;
	while (lo < hi) {
		size_t i = lo + (hi - lo) / 2;
		if (first[i] < second[want - i - 1]) {
			lo = i + 1;
		} else {
			hi = i;
		}
	}
	size_t i = lo, j = want - lo;
	if (i == 0) {
		return second[j - 1];
	}
	if (j == 0) {
		return first[i - 1];
	}
	return first[i - 1] > second[j - 1] ? first[i - 1] : second[j - 1];
}
