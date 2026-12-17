#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool all_fit(const int64_t *starts, size_t starts_len, const int64_t *lengths, size_t lengths_len) {
	(void)lengths_len;
	for (size_t i = 0; i < starts_len; i++) {
		for (size_t j = i + 1; j < starts_len; j++) {
			if (starts[i] < starts[j] + lengths[j] && starts[j] < starts[i] + lengths[i]) {
				return false;
			}
		}
	}
	return true;
}
