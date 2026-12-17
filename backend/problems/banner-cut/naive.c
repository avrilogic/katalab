#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *shortest_cut(const char *banner, const char *word) {
	size_t n = strlen(banner);
	int64_t need[26] = {0};
	for (size_t i = 0; word[i] != '\0'; i++) {
		need[word[i] - 'a']++;
	}
	size_t best_start = 0, best_len = n + 1;
	for (size_t start = 0; start < n; start++) {
		int64_t have[26] = {0};
		for (size_t end = start; end < n; end++) {
			have[banner[end] - 'a']++;
			bool covered = true;
			for (size_t i = 0; i < 26; i++) {
				if (have[i] < need[i]) {
					covered = false;
				}
			}
			if (covered) {
				if (end - start + 1 < best_len) {
					best_start = start;
					best_len = end - start + 1;
				}
				break;
			}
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
