#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t count_snippets(const char *strip) {
	size_t n = strlen(strip);
	size_t cap = n * (n + 1) / 2 + 1, nodes = 1;
	uint32_t (*next)[26] = calloc(cap, sizeof *next); /* suffix trie; 0 is the root */
	if (next == NULL) {
		abort();
	}
	for (size_t i = 0; i < n; i++) {
		uint32_t node = 0;
		for (size_t j = i; j < n; j++) {
			uint32_t *slot = &next[node][strip[j] - 'a'];
			if (*slot == 0) {
				*slot = (uint32_t)nodes++;
			}
			node = *slot;
		}
	}
	free(next);
	return (int64_t)(nodes - 1);
}
