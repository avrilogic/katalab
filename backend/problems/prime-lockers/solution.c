#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t prime_lockers(int64_t n) {
	if (n < 3) {
		return 0;
	}
	size_t size = (size_t)n;
	bool *composite = calloc(size, sizeof *composite);
	if (composite == NULL) {
		abort();
	}
	int64_t count = 0;
	for (size_t p = 2; p < size; p++) {
		if (composite[p]) {
			continue;
		}
		count++;
		for (size_t m = p * p; m < size; m += p) {
			composite[m] = true;
		}
	}
	free(composite);
	return count;
}
