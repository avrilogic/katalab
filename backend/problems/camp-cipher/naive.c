#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t count_readings(const char *digits) {
	size_t n = strlen(digits), top = 0;
	size_t *stack = malloc((2 * n + 2) * sizeof *stack);
	if (stack == NULL) {
		abort();
	}
	int64_t count = 0;
	stack[top++] = 0;
	while (top > 0) {
		size_t i = stack[--top];
		if (i == n) {
			count = (count + 1) % 1000000007;
		} else if (digits[i] != '0') {
			stack[top++] = i + 1;
			if (i + 1 < n) {
				int pair = (digits[i] - '0') * 10 + (digits[i + 1] - '0');
				if (pair >= 10 && pair <= 32) {
					stack[top++] = i + 2;
				}
			}
		}
	}
	free(stack);
	return count;
}
