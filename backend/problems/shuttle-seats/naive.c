#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool seats_enough(int64_t capacity, const int64_t *groups, size_t groups_len, const int64_t *boards, size_t boards_len,
				  const int64_t *rides, size_t rides_len) {
	(void)boards_len;
	(void)rides_len;
	for (size_t k = 0; k < groups_len; k++) {
		int64_t b = boards[k], load = 0;
		for (size_t i = 0; i < groups_len; i++) {
			if (boards[i] <= b && b < boards[i] + rides[i]) {
				load += groups[i];
			}
		}
		if (load > capacity) {
			return false;
		}
	}
	return true;
}
