#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t *cut_train(const char *wagons, size_t *out_len) {
	size_t n = strlen(wagons), last[256] = {0};
	for (size_t i = 0; i < n; i++) {
		last[(unsigned char)wagons[i]] = i;
	}
	int64_t *parts = malloc((n + 1) * sizeof *parts);
	if (parts == NULL) {
		abort();
	}
	size_t count = 0, start = 0, end = 0;
	for (size_t i = 0; i < n; i++) {
		size_t l = last[(unsigned char)wagons[i]];
		if (l > end) {
			end = l;
		}
		if (i == end) {
			parts[count++] = (int64_t)(end - start + 1);
			start = i + 1;
		}
	}
	*out_len = count;
	return parts;
}
