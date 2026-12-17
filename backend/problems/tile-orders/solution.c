#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static void place(char *rest, size_t n, size_t depth, char **out, size_t *count) {
	if (depth == n) {
		char *s = malloc(n + 1);
		if (s == NULL) {
			abort();
		}
		memcpy(s, rest, n + 1);
		out[(*count)++] = s;
		return;
	}
	for (size_t i = depth; i < n; i++) {
		char t = rest[depth];
		rest[depth] = rest[i];
		rest[i] = t;
		place(rest, n, depth + 1, out, count);
		rest[i] = rest[depth];
		rest[depth] = t;
	}
}

char **all_orders(const char *letters, size_t *out_len) {
	size_t n = strlen(letters), total = 1;
	for (size_t k = 2; k <= n; k++) {
		total *= k;
	}
	char *rest = malloc(n + 1);
	char **out = malloc(total * sizeof *out);
	if (rest == NULL || out == NULL) {
		abort();
	}
	memcpy(rest, letters, n + 1);
	*out_len = 0;
	place(rest, n, 0, out, out_len);
	free(rest);
	return out;
}
