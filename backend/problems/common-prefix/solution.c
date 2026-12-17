#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *shared_prefix(const char *const *words, size_t words_len) {
	size_t length = words_len > 0 ? strlen(words[0]) : 0;
	for (size_t w = 1; w < words_len; w++) {
		size_t i = 0;
		while (i < length && words[w][i] == words[0][i]) {
			i++;
		}
		length = i;
	}
	char *out = malloc(length + 1);
	if (out == NULL) {
		abort();
	}
	if (length > 0) {
		memcpy(out, words[0], length);
	}
	out[length] = '\0';
	return out;
}
