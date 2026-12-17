#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t find_shelf(const int64_t *labels, size_t labels_len, int64_t wanted) {
	size_t lo = 0, hi = labels_len;
	while (lo < hi) {
		size_t mid = lo + (hi - lo) / 2;
		if (labels[mid] == wanted) {
			return (int64_t)mid;
		}
		if (labels[mid] < wanted) {
			lo = mid + 1;
		} else {
			hi = mid;
		}
	}
	return -1;
}
