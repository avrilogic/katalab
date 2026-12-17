#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool balanced(const char *code) {
	size_t n = strlen(code), top = 0;
	char *stack = malloc(n + 1);
	if (stack == NULL) {
		abort();
	}
	bool ok = true;
	for (size_t i = 0; i < n && ok; i++) {
		char c = code[i];
		if (c == '(' || c == '[' || c == '{') {
			stack[top++] = c;
		} else if (c == ')' || c == ']' || c == '}') {
			char want = c == ')' ? '(' : c == ']' ? '[' : '{';
			ok = top > 0 && stack[--top] == want;
		}
	}
	free(stack);
	return ok && top == 0;
}
