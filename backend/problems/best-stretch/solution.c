#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t best_stretch(const int64_t *changes, size_t changes_len) {
	int64_t best = changes[0], cur = changes[0];
	for (size_t i = 1; i < changes_len; i++) {
		cur = cur + changes[i] > changes[i] ? cur + changes[i] : changes[i];
		if (cur > best) {
			best = cur;
		}
	}
	return best;
}
