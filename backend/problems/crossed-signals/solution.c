#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool is_mix(const char *first, const char *second, const char *heard) {
	size_t n = strlen(first), m = strlen(second);
	if (n + m != strlen(heard)) {
		return false;
	}
	bool *ok = calloc(m + 1, sizeof *ok);
	if (ok == NULL) {
		abort();
	}
	for (size_t i = 0; i <= n; i++) {
		for (size_t j = 0; j <= m; j++) {
			if (i == 0 && j == 0) {
				ok[j] = true;
				continue;
			}
			char c = heard[i + j - 1];
			ok[j] = (i > 0 && ok[j] && first[i - 1] == c) || (j > 0 && ok[j - 1] && second[j - 1] == c);
		}
	}
	bool result = ok[m];
	free(ok);
	return result;
}
