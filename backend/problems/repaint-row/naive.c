#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t longest_repaint(const char *fence, int64_t k) {
	size_t n = strlen(fence);
	int64_t best = 0;
	for (size_t start = 0; start < n; start++) {
		int64_t count[26] = {0}, top = 0;
		for (size_t end = start; end < n; end++) {
			size_t c = (size_t)(fence[end] - 'A');
			count[c]++;
			if (count[c] > top) {
				top = count[c];
			}
			int64_t length = (int64_t)(end - start + 1);
			if (length - top <= k && length > best) {
				best = length;
			}
		}
	}
	return best;
}
