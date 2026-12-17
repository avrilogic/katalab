#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t cheapest_climb(const int64_t *tolls, size_t tolls_len) {
	int64_t a = 0, b = 0;
	for (size_t i = 0; i < tolls_len; i++) {
		int64_t c = (a < b ? a : b) + tolls[i];
		a = b;
		b = c;
	}
	return a < b ? a : b;
}
