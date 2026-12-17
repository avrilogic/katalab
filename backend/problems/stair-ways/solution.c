#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t stair_ways(int64_t steps) {
	int64_t here = 1, ahead = 1;
	for (int64_t i = 0; i < steps; i++) {
		int64_t next = here + ahead;
		here = ahead;
		ahead = next;
	}
	return here;
}
