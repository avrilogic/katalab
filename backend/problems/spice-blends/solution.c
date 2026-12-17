#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static int by_text(const void *a, const void *b) {
	return strcmp(*(char *const *)a, *(char *const *)b);
}

static char *key(const char *label) {
	size_t count[26] = {0}, n = 0;
	for (const char *p = label; *p != '\0'; p++) {
		count[*p - 'a']++;
		n++;
	}
	char *out = malloc(n + 1);
	if (out == NULL) {
		abort();
	}
	size_t at = 0;
	for (size_t letter = 0; letter < 26; letter++) {
		for (size_t k = 0; k < count[letter]; k++) {
			out[at++] = (char)('a' + letter);
		}
	}
	out[at] = '\0';
	return out;
}

int64_t count_blends(const char *const *labels, size_t labels_len) {
	char **keys = malloc((labels_len + 1) * sizeof *keys);
	if (keys == NULL) {
		abort();
	}
	for (size_t i = 0; i < labels_len; i++) {
		keys[i] = key(labels[i]);
	}
	qsort(keys, labels_len, sizeof *keys, by_text);
	int64_t blends = 0;
	for (size_t i = 0; i < labels_len; i++) {
		if (i == 0 || strcmp(keys[i], keys[i - 1]) != 0) {
			blends++;
		}
	}
	for (size_t i = 0; i < labels_len; i++) {
		free(keys[i]);
	}
	free(keys);
	return blends;
}
