#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t longest_fresh(const char *log) {
	int64_t last[128];
	for (size_t k = 0; k < 128; k++) {
		last[k] = -1;
	}
	int64_t best = 0, start = 0;
	for (int64_t i = 0; log[i] != '\0'; i++) {
		unsigned char c = (unsigned char)log[i] & 127;
		if (last[c] >= start) {
			start = last[c] + 1;
		}
		last[c] = i;
		if (i - start + 1 > best) {
			best = i - start + 1;
		}
	}
	return best;
}
