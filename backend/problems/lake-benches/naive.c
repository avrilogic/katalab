#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_circle(const int64_t *visitors, size_t visitors_len) {
	size_t n = visitors_len;
	if (n == 1) {
		return visitors[0];
	}
	int64_t best = 0;
	for (size_t cut = 0; cut < n; cut++) {
		int64_t take = 0, skip = 0;
		for (size_t k = 1; k < n; k++) {
			int64_t t = skip + visitors[(cut + k) % n];
			skip = take > skip ? take : skip;
			take = t;
		}
		if (take > best) {
			best = take;
		}
		if (skip > best) {
			best = skip;
		}
	}
	return best;
}
