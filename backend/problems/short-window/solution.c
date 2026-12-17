#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t shortest_shift(int64_t target, const int64_t *loads, size_t loads_len) {
	size_t best = 0, start = 0;
	int64_t total = 0;
	for (size_t end = 0; end < loads_len; end++) {
		total += loads[end];
		while (total >= target) {
			size_t length = end - start + 1;
			if (best == 0 || length < best) {
				best = length;
			}
			total -= loads[start++];
		}
	}
	return (int64_t)best;
}
