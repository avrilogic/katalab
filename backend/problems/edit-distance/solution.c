#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t typo_distance(const char *typed, const char *meant) {
	size_t n = strlen(typed), m = strlen(meant);
	int64_t *row = malloc((m + 1) * sizeof *row);
	if (row == NULL) {
		abort();
	}
	for (size_t j = 0; j <= m; j++) {
		row[j] = (int64_t)j;
	}
	for (size_t i = 1; i <= n; i++) {
		int64_t diagonal = row[0];
		row[0] = (int64_t)i;
		for (size_t j = 1; j <= m; j++) {
			int64_t above = row[j];
			if (typed[i - 1] == meant[j - 1]) {
				row[j] = diagonal;
			} else {
				int64_t best = diagonal < above ? diagonal : above;
				row[j] = 1 + (best < row[j - 1] ? best : row[j - 1]);
			}
			diagonal = above;
		}
	}
	int64_t r = row[m];
	free(row);
	return r;
}
