#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int by_value(const void *a, const void *b) {
	int64_t x = *(const int64_t *)a, y = *(const int64_t *)b;
	return (x > y) - (x < y);
}

bool all_in_runs(const int64_t *tiles, size_t tiles_len, int64_t w) {
	if (tiles_len % (size_t)w != 0) {
		return false;
	}
	int64_t *nums = malloc((tiles_len + 1) * sizeof *nums);
	int64_t *left = malloc((tiles_len + 1) * sizeof *left);
	if (nums == NULL || left == NULL) {
		abort();
	}
	for (size_t i = 0; i < tiles_len; i++) {
		nums[i] = tiles[i];
	}
	qsort(nums, tiles_len, sizeof *nums, by_value);
	size_t m = 0;
	for (size_t i = 0; i < tiles_len; i++) {
		if (m > 0 && nums[m - 1] == nums[i]) {
			left[m - 1]++;
		} else {
			nums[m] = nums[i];
			left[m++] = 1;
		}
	}
	bool ok = true;
	for (size_t i = 0; i < m && ok; i++) {
		int64_t k = left[i];
		for (int64_t d = 1; d < w && k > 0 && ok; d++) {
			size_t j = i + (size_t)d;
			if (j >= m || nums[j] != nums[i] + d || left[j] < k) {
				ok = false;
			} else {
				left[j] -= k;
			}
		}
	}
	free(nums);
	free(left);
	return ok;
}
