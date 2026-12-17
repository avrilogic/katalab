#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

char *letter_order(const char *const *words, size_t words_len) {
	bool used[26] = {false}, edge[26][26] = {{false}};
	int before[26] = {0};
	char *out = calloc(27, 1);
	if (out == NULL) {
		abort();
	}
	for (size_t i = 0; i < words_len; i++) {
		for (const char *p = words[i]; *p != '\0'; p++) {
			used[*p - 'a'] = true;
		}
	}
	for (size_t i = 1; i < words_len; i++) {
		const char *a = words[i - 1], *b = words[i];
		size_t k = 0;
		while (a[k] != '\0' && a[k] == b[k]) {
			k++;
		}
		if (a[k] == '\0' || b[k] == '\0') {
			if (b[k] == '\0' && a[k] != '\0') {
				return out; /* A longer word before its own beginning. */
			}
			continue;
		}
		int x = a[k] - 'a', y = b[k] - 'a';
		if (!edge[x][y]) {
			edge[x][y] = true;
			before[y]++;
		}
	}
	int total = 0;
	for (int c = 0; c < 26; c++) {
		total += used[c];
	}
	size_t len = 0;
	for (;;) {
		int c = 0;
		while (c < 26 && !(used[c] && before[c] == 0)) {
			c++;
		}
		if (c == 26) {
			break;
		}
		used[c] = false;
		out[len++] = (char)('a' + c);
		for (int d = 0; d < 26; d++) {
			if (edge[c][d]) {
				before[d]--;
			}
		}
	}
	if ((int)len != total) {
		out[0] = '\0';
	}
	return out;
}
