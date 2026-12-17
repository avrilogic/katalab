#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t find_seat(const int64_t *seats, size_t seats_len, int64_t wanted) {
	int64_t lo = 0, hi = (int64_t)seats_len - 1;
	while (lo <= hi) {
		int64_t mid = lo + (hi - lo) / 2;
		int64_t l = seats[lo], m = seats[mid], h = seats[hi];
		if (m == wanted) {
			return mid;
		}
		if (l <= m) {
			if (l <= wanted && wanted < m) {
				hi = mid - 1;
			} else {
				lo = mid + 1;
			}
		} else if (m < wanted && wanted <= h) {
			lo = mid + 1;
		} else {
			hi = mid - 1;
		}
	}
	return -1;
}
