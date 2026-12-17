#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *remaining_carts(const int64_t *carts, size_t carts_len, size_t *out_len) {
	int64_t *stack = malloc((carts_len + 1) * sizeof *stack);
	if (stack == NULL) {
		abort();
	}
	size_t top = 0;
	for (size_t i = 0; i < carts_len; i++) {
		int64_t c = carts[i];
		bool alive = true;
		while (alive && c < 0 && top > 0 && stack[top - 1] > 0) {
			int64_t east = stack[top - 1];
			if (east <= -c) {
				top--;
			}
			if (east >= -c) {
				alive = false;
			}
		}
		if (alive) {
			stack[top++] = c;
		}
	}
	*out_len = top;
	return stack;
}
