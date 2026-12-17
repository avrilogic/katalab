#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t longest_repaint(const char *fence, int64_t k) {
	size_t n = strlen(fence), start = 0, top = 0;
	size_t count[26] = {0};
	for (size_t end = 0; end < n; end++) {
		size_t c = (size_t)(fence[end] - 'A');
		count[c]++;
		if (count[c] > top) {
			top = count[c];
		}
		if ((int64_t)(end - start + 1 - top) > k) {
			count[fence[start] - 'A']--;
			start++;
		}
	}
	return (int64_t)(n - start);
}
