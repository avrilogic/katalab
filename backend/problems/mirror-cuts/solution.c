#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static bool mirrored(const char *r, size_t i, size_t j) {
	for (; i < j; i++, j--) {
		if (r[i] != r[j]) {
			return false;
		}
	}
	return true;
}

static int64_t ways(const char *r, size_t n, size_t i) {
	if (i == n) {
		return 1;
	}
	int64_t total = 0;
	for (size_t j = i; j < n; j++) {
		if (mirrored(r, i, j)) {
			total += ways(r, n, j + 1);
		}
	}
	return total;
}

int64_t mirror_cuts(const char *ribbon) {
	return ways(ribbon, strlen(ribbon), 0);
}
