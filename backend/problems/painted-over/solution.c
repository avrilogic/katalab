#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t count_keepings(const char *banner, const char *word) {
	const int64_t mod = 1000000007;
	size_t m = strlen(word);
	int64_t *ways = calloc(m + 1, sizeof *ways);
	if (ways == NULL) {
		abort();
	}
	ways[0] = 1;
	for (size_t i = 0; banner[i] != '\0'; i++) {
		for (size_t j = m; j > 0; j--) {
			if (word[j - 1] == banner[i]) {
				ways[j] = (ways[j] + ways[j - 1]) % mod;
			}
		}
	}
	int64_t result = ways[m];
	free(ways);
	return result;
}
