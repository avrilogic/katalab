#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *paper_multiply(const char *a, const char *b) {
	size_t n = strlen(a), m = strlen(b);
	int *digits = calloc(n + m, sizeof *digits);
	char *out = malloc(n + m + 1);
	if (digits == NULL || out == NULL) {
		abort();
	}
	for (size_t i = n; i-- > 0;) {
		for (size_t j = m; j-- > 0;) {
			int total = digits[i + j + 1] + (a[i] - '0') * (b[j] - '0');
			digits[i + j + 1] = total % 10;
			digits[i + j] += total / 10;
		}
	}
	size_t k = 0;
	while (k + 1 < n + m && digits[k] == 0) {
		k++;
	}
	size_t len = 0;
	for (; k < n + m; k++) {
		out[len++] = (char)('0' + digits[k]);
	}
	out[len] = '\0';
	free(digits);
	return out;
}
