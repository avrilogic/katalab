#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t prime_lockers(int64_t n) {
	int64_t count = 0;
	for (int64_t k = 2; k < n; k++) {
		int64_t d = 2;
		while (d * d <= k && k % d != 0) {
			d++;
		}
		if (d * d > k) {
			count++;
		}
	}
	return count;
}
