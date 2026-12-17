#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t fewest_coins(const int64_t *coins, size_t coins_len, int64_t amount) {
	size_t total = (size_t)amount;
	int64_t none = amount + 1;
	int64_t *fewest = malloc((total + 1) * sizeof *fewest);
	if (fewest == NULL) {
		abort();
	}
	fewest[0] = 0;
	for (size_t a = 1; a <= total; a++) {
		fewest[a] = none;
		for (size_t i = 0; i < coins_len; i++) {
			size_t c = (size_t)coins[i];
			if (c <= a && fewest[a - c] + 1 < fewest[a]) {
				fewest[a] = fewest[a - c] + 1;
			}
		}
	}
	int64_t r = fewest[total] == none ? -1 : fewest[total];
	free(fewest);
	return r;
}
