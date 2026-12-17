#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool matches(const char *code, const char *pattern) {
	size_t n = strlen(code), m = strlen(pattern), w = m + 1;
	bool *ok = calloc((n + 1) * w, sizeof *ok);
	if (ok == NULL) {
		abort();
	}
	ok[n * w + m] = true;
	for (size_t i = n + 1; i-- > 0;) {
		for (size_t j = m; j-- > 0;) {
			bool first = i < n && (pattern[j] == code[i] || pattern[j] == '.');
			if (j + 1 < m && pattern[j + 1] == '*') {
				ok[i * w + j] = ok[i * w + j + 2] || (first && ok[(i + 1) * w + j]);
			} else {
				ok[i * w + j] = first && ok[(i + 1) * w + j + 1];
			}
		}
	}
	bool result = ok[0];
	free(ok);
	return result;
}
