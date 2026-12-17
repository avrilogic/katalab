#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t largest_banner(const int64_t *heights, size_t heights_len) {
	size_t *stack = malloc((heights_len + 1) * sizeof *stack);
	if (stack == NULL) {
		abort();
	}
	size_t top = 0;
	int64_t best = 0;
	for (size_t i = 0; i <= heights_len; i++) {
		int64_t h = i < heights_len ? heights[i] : 0;
		while (top > 0 && heights[stack[top - 1]] >= h) {
			int64_t height = heights[stack[--top]];
			size_t left = top > 0 ? stack[top - 1] + 1 : 0;
			int64_t area = height * (int64_t)(i - left);
			if (area > best) {
				best = area;
			}
		}
		stack[top++] = i;
	}
	free(stack);
	return best;
}
