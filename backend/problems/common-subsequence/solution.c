#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t shared_notes(const char *first, const char *second) {
	size_t m = strlen(second);
	int64_t *prev = calloc(m + 1, sizeof *prev);
	int64_t *row = calloc(m + 1, sizeof *row);
	if (prev == NULL || row == NULL) {
		abort();
	}
	for (; *first != '\0'; first++) {
		row[0] = 0;
		for (size_t j = 0; j < m; j++) {
			if (*first == second[j]) {
				row[j + 1] = prev[j] + 1;
			} else {
				row[j + 1] = prev[j + 1] > row[j] ? prev[j + 1] : row[j];
			}
		}
		int64_t *t = prev;
		prev = row;
		row = t;
	}
	int64_t r = prev[m];
	free(prev);
	free(row);
	return r;
}
