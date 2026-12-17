#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t largest_banner(const int64_t *heights, size_t heights_len) {
	int64_t best = 0;
	for (size_t i = 0; i < heights_len; i++) {
		int64_t lowest = heights[i];
		for (size_t j = i; j < heights_len; j++) {
			if (heights[j] < lowest) {
				lowest = heights[j];
			}
			int64_t area = lowest * (int64_t)(j - i + 1);
			if (area > best) {
				best = area;
			}
		}
	}
	return best;
}
