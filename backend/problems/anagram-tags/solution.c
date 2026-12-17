#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool is_rearrangement(const char *written, const char *printed) {
	int64_t count[26] = {0};
	for (; *written != '\0'; written++) {
		count[*written - 'a']++;
	}
	for (; *printed != '\0'; printed++) {
		count[*printed - 'a']--;
	}
	for (size_t i = 0; i < 26; i++) {
		if (count[i] != 0) {
			return false;
		}
	}
	return true;
}
