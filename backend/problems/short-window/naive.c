#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t shortest_shift(int64_t target, const int64_t *loads, size_t loads_len) {
	int64_t best = 0;
	for (size_t i = 0; i < loads_len; i++) {
		int64_t total = 0;
		for (size_t j = i; j < loads_len; j++) {
			total += loads[j];
			if (total >= target) {
				int64_t l = (int64_t)(j - i + 1);
				if (best == 0 || l < best) {
					best = l;
				}
				break;
			}
		}
	}
	return best;
}
