#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static const char *const letters[10] = {"", "ae", "bcd", "fgh", "io", "jkl", "mn", "pqr", "stu", "vwxyz"};

static void spell(const char *digits, size_t n, size_t i, char *word, char **out, size_t *count) {
	if (i == n) {
		char *s = malloc(n + 1);
		if (s == NULL) {
			abort();
		}
		memcpy(s, word, n + 1);
		out[(*count)++] = s;
		return;
	}
	for (const char *c = letters[digits[i] - '0']; *c != '\0'; c++) {
		word[i] = *c;
		spell(digits, n, i + 1, word, out, count);
	}
}

char **pager_words(const char *digits, size_t *out_len) {
	size_t n = strlen(digits), total = n > 0 ? 1 : 0;
	for (size_t i = 0; i < n; i++) {
		total *= strlen(letters[digits[i] - '0']);
	}
	char *word = calloc(n + 1, 1);
	char **out = malloc((total + 1) * sizeof *out);
	if (word == NULL || out == NULL) {
		abort();
	}
	*out_len = 0;
	if (n > 0) {
		spell(digits, n, 0, word, out, out_len);
	}
	free(word);
	return out;
}
