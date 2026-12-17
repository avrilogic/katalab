#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct spot {
	int64_t at, paid;
};

int64_t cheapest_climb(const int64_t *tolls, size_t tolls_len) {
	int64_t n = (int64_t)tolls_len, best = INT64_MAX;
	struct spot *stack = malloc((2 * tolls_len + 2) * sizeof *stack);
	if (stack == NULL) {
		abort();
	}
	size_t top = 0;
	stack[top++] = (struct spot){-1, 0};
	while (top > 0) {
		struct spot s = stack[--top];
		for (int64_t step = s.at + 1; step <= s.at + 2; step++) {
			if (step >= n) {
				if (s.paid < best) {
					best = s.paid;
				}
			} else {
				stack[top++] = (struct spot){step, s.paid + tolls[step]};
			}
		}
	}
	free(stack);
	return best;
}
