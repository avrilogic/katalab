#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t *stack_log(const char *const *ops, size_t ops_len, const int64_t *weights, size_t weights_len, size_t *out_len) {
	(void)weights_len;
	int64_t *lightest = malloc((ops_len + 1) * sizeof *lightest);
	int64_t *out = malloc((ops_len + 1) * sizeof *out);
	if (lightest == NULL || out == NULL) {
		abort();
	}
	size_t top = 0, n = 0;
	for (size_t i = 0; i < ops_len; i++) {
		if (strcmp(ops[i], "push") == 0) {
			int64_t w = weights[i];
			lightest[top] = top > 0 && lightest[top - 1] < w ? lightest[top - 1] : w;
			top++;
		} else if (strcmp(ops[i], "pop") == 0) {
			top--;
		} else {
			out[n++] = lightest[top - 1];
		}
	}
	free(lightest);
	*out_len = n;
	return out;
}
