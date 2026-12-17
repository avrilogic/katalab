#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool has_repeat(const int64_t *badges, size_t badges_len) {
	for (size_t i = 0; i < badges_len; i++) {
		for (size_t j = i + 1; j < badges_len; j++) {
			if (badges[i] == badges[j]) {
				return true;
			}
		}
	}
	return false;
}
