#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_route(const int64_t *donations, size_t donations_len) {
	int64_t before = 0, best = 0;
	for (size_t i = 0; i < donations_len; i++) {
		int64_t take = before + donations[i];
		before = best;
		if (take > best) {
			best = take;
		}
	}
	return best;
}
