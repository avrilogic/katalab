#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool can_split(const char *tape, const char *const *words, size_t words_len) {
	size_t n = strlen(tape);
	bool *ok = calloc(n + 1, sizeof *ok);
	if (ok == NULL) {
		abort();
	}
	ok[0] = true;
	for (size_t end = 1; end <= n; end++) {
		for (size_t w = 0; w < words_len && !ok[end]; w++) {
			size_t len = strlen(words[w]);
			if (len > 0 && len <= end && ok[end - len] && strncmp(tape + end - len, words[w], len) == 0) {
				ok[end] = true;
			}
		}
	}
	bool result = ok[n];
	free(ok);
	return result;
}
