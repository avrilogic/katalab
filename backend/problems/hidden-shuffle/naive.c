#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

static int by_char(const void *a, const void *b) {
	return *(const char *)a - *(const char *)b;
}

bool hides_shuffle(const char *word, const char *message) {
	size_t m = strlen(word), n = strlen(message);
	char *target = malloc(m + 1), *part = malloc(m + 1);
	if (target == NULL || part == NULL) {
		abort();
	}
	memcpy(target, word, m);
	qsort(target, m, 1, by_char);
	bool found = false;
	for (size_t i = 0; i + m <= n && !found; i++) {
		memcpy(part, message + i, m);
		qsort(part, m, 1, by_char);
		found = memcmp(part, target, m) == 0;
	}
	free(target);
	free(part);
	return found;
}
