#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t evaluate(const char *const *tokens, size_t tokens_len) {
	int64_t *stack = malloc((tokens_len + 1) * sizeof *stack);
	if (stack == NULL) {
		abort();
	}
	size_t top = 0;
	for (size_t i = 0; i < tokens_len; i++) {
		const char *t = tokens[i];
		if (strlen(t) == 1 && strchr("+-*/", t[0]) != NULL) {
			int64_t b = stack[--top], a = stack[--top];
			stack[top++] = t[0] == '+' ? a + b : t[0] == '-' ? a - b : t[0] == '*' ? a * b : a / b;
		} else {
			stack[top++] = strtoll(t, NULL, 10);
		}
	}
	int64_t r = stack[top - 1];
	free(stack);
	return r;
}
