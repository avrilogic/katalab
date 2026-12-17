#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool even_loads(const int64_t *crates, size_t crates_len) {
	int64_t total = 0;
	for (size_t i = 0; i < crates_len; i++) {
		total += crates[i];
	}
	if (total % 2 != 0) {
		return false;
	}
	int64_t half = total / 2;
	bool *reach = calloc((size_t)half + 1, sizeof *reach);
	if (reach == NULL) {
		abort();
	}
	reach[0] = true;
	for (size_t i = 0; i < crates_len; i++) {
		for (int64_t s = half; s >= crates[i]; s--) {
			if (reach[s - crates[i]]) {
				reach[s] = true;
			}
		}
	}
	bool result = reach[half];
	free(reach);
	return result;
}
