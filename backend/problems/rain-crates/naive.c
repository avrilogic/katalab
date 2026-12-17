#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t trapped_water(const int64_t *stacks, size_t stacks_len) {
	int64_t water = 0;
	for (size_t i = 0; i < stacks_len; i++) {
		int64_t left = 0, right = 0;
		for (size_t j = 0; j <= i; j++) {
			if (stacks[j] > left) {
				left = stacks[j];
			}
		}
		for (size_t j = i; j < stacks_len; j++) {
			if (stacks[j] > right) {
				right = stacks[j];
			}
		}
		water += (left < right ? left : right) - stacks[i];
	}
	return water;
}
