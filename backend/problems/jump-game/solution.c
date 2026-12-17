#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool can_cross(const int64_t *stones, size_t stones_len) {
	int64_t far = 0;
	for (size_t i = 0; i < stones_len; i++) {
		if ((int64_t)i > far) {
			return false;
		}
		if ((int64_t)i + stones[i] > far) {
			far = (int64_t)i + stones[i];
		}
	}
	return true;
}
