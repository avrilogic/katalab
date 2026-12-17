#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *sorted_pair(const int64_t *prices, size_t prices_len, int64_t budget, size_t *out_len) {
	int64_t *out = malloc(2 * sizeof *out);
	if (out == NULL) {
		abort();
	}
	*out_len = 0;
	if (prices_len < 2) {
		return out;
	}
	size_t i = 0, j = prices_len - 1;
	while (i < j) {
		int64_t total = prices[i] + prices[j];
		if (total == budget) {
			out[0] = (int64_t)i;
			out[1] = (int64_t)j;
			*out_len = 2;
			break;
		}
		if (total < budget) {
			i++;
		} else {
			j--;
		}
	}
	return out;
}
