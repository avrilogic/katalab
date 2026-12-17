#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t count_ones(int64_t n) {
	int64_t count = 0;
	while (n != 0) {
		n &= n - 1;
		count++;
	}
	return count;
}
