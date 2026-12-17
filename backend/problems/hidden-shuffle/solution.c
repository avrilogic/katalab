#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

bool hides_shuffle(const char *word, const char *message) {
	size_t m = strlen(word), n = strlen(message);
	if (m > n) {
		return false;
	}
	size_t need[26] = {0}, have[26] = {0};
	for (size_t i = 0; i < m; i++) {
		need[word[i] - 'a']++;
	}
	for (size_t i = 0; i < n; i++) {
		have[message[i] - 'a']++;
		if (i >= m) {
			have[message[i - m] - 'a']--;
		}
		if (i + 1 >= m && memcmp(have, need, sizeof need) == 0) {
			return true;
		}
	}
	return false;
}
