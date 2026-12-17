#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t widest_tank(const int64_t *walls, size_t walls_len) {
	int64_t best = 0;
	if (walls_len < 2) {
		return 0;
	}
	size_t i = 0, j = walls_len - 1;
	while (i < j) {
		int64_t low = walls[i] < walls[j] ? walls[i] : walls[j];
		int64_t area = (int64_t)(j - i) * low;
		if (area > best) {
			best = area;
		}
		if (walls[i] < walls[j]) {
			i++;
		} else {
			j--;
		}
	}
	return best;
}
