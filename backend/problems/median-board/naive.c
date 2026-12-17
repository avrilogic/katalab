#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t median_total(const int64_t *guesses, size_t guesses_len) {
	int64_t *sorted = malloc((guesses_len + 1) * sizeof *sorted);
	if (sorted == NULL) {
		abort();
	}
	int64_t total = 0;
	for (size_t m = 0; m < guesses_len; m++) {
		/* Keep the guesses so far sorted: move the larger ones up by one. */
		size_t i = m;
		while (i > 0 && sorted[i - 1] > guesses[m]) {
			sorted[i] = sorted[i - 1];
			i--;
		}
		sorted[i] = guesses[m];
		total += sorted[m / 2];
	}
	free(sorted);
	return total;
}
