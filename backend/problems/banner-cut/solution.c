#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *shortest_cut(const char *banner, const char *word) {
	size_t n = strlen(banner), missing = strlen(word);
	int64_t need[26] = {0};
	for (size_t i = 0; word[i] != '\0'; i++) {
		need[word[i] - 'a']++;
	}
	size_t best_start = 0, best_len = n + 1, start = 0;
	for (size_t end = 0; end < n; end++) {
		int c = banner[end] - 'a';
		if (need[c] > 0) {
			missing--;
		}
		need[c]--;
		while (missing == 0) {
			if (end - start + 1 < best_len) {
				best_start = start;
				best_len = end - start + 1;
			}
			int d = banner[start] - 'a';
			need[d]++;
			if (need[d] > 0) {
				missing++;
			}
			start++;
		}
	}
	if (best_len > n) {
		best_len = 0;
	}
	char *out = malloc(best_len + 1);
	if (out == NULL) {
		abort();
	}
	memcpy(out, banner + best_start, best_len);
	out[best_len] = '\0';
	return out;
}
