#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *days_until_warmer(const int64_t *temps, size_t temps_len, size_t *out_len) {
	int64_t *out = calloc(temps_len + 1, sizeof *out);
	size_t *waiting = malloc((temps_len + 1) * sizeof *waiting);
	if (out == NULL || waiting == NULL) {
		abort();
	}
	size_t top = 0;
	for (size_t i = 0; i < temps_len; i++) {
		while (top > 0 && temps[waiting[top - 1]] < temps[i]) {
			size_t j = waiting[--top];
			out[j] = (int64_t)(i - j);
		}
		waiting[top++] = i;
	}
	free(waiting);
	*out_len = temps_len;
	return out;
}
