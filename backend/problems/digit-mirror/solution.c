#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t reverse_digits(int64_t x) {
	int64_t rest = x < 0 ? -x : x, result = 0;
	while (rest > 0) {
		result = result * 10 + rest % 10;
		rest /= 10;
	}
	if (x < 0) {
		result = -result;
	}
	return result < INT32_MIN || result > INT32_MAX ? 0 : result;
}
