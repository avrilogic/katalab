#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t row(const int64_t *vals, size_t n) {
	int64_t take = 0, skip = 0;
	for (size_t i = 0; i < n; i++) {
		int64_t t = skip + vals[i];
		skip = take > skip ? take : skip;
		take = t;
	}
	return take > skip ? take : skip;
}

int64_t best_circle(const int64_t *visitors, size_t visitors_len) {
	if (visitors_len == 0) {
		return 0;
	}
	if (visitors_len == 1) {
		return visitors[0];
	}
	int64_t a = row(visitors + 1, visitors_len - 1), b = row(visitors, visitors_len - 1);
	return a > b ? a : b;
}
