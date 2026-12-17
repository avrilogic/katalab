#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t trapped_water(const int64_t *stacks, size_t stacks_len) {
	if (stacks_len == 0) {
		return 0;
	}
	size_t lo = 0, hi = stacks_len - 1;
	int64_t left = 0, right = 0, water = 0;
	while (lo < hi) {
		if (stacks[lo] < stacks[hi]) {
			if (stacks[lo] > left) {
				left = stacks[lo];
			}
			water += left - stacks[lo++];
		} else {
			if (stacks[hi] > right) {
				right = stacks[hi];
			}
			water += right - stacks[hi--];
		}
	}
	return water;
}
