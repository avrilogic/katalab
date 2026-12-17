#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t widest_tank(const int64_t *walls, size_t walls_len) {
	int64_t best = 0;
	for (size_t i = 0; i < walls_len; i++) {
		for (size_t j = i + 1; j < walls_len; j++) {
			int64_t low = walls[i] < walls[j] ? walls[i] : walls[j];
			if ((int64_t)(j - i) * low > best) {
				best = (int64_t)(j - i) * low;
			}
		}
	}
	return best;
}
