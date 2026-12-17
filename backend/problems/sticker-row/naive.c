#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t fewest_stickers(const int64_t *points, size_t points_len) {
	size_t n = points_len;
	int64_t *give = malloc((n + 1) * sizeof *give);
	if (give == NULL) {
		abort();
	}
	for (size_t i = 0; i < n; i++) {
		give[i] = 1;
	}
	size_t i = 0;
	while (i < n) {
		if (i > 0 && points[i] > points[i - 1] && give[i] <= give[i - 1]) {
			give[i] = give[i - 1] + 1;
			i = 0;
		} else if (i + 1 < n && points[i] > points[i + 1] && give[i] <= give[i + 1]) {
			give[i] = give[i + 1] + 1;
			i = 0;
		} else {
			i++;
		}
	}
	int64_t total = 0;
	for (size_t k = 0; k < n; k++) {
		total += give[k];
	}
	free(give);
	return total;
}
