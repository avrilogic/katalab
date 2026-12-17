#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t count_readings(const char *digits) {
	const int64_t mod = 1000000007;
	int64_t prev = 1, cur = 1;
	for (size_t i = 0; digits[i] != '\0'; i++) {
		int64_t ways = digits[i] != '0' ? cur : 0;
		if (i > 0) {
			int pair = (digits[i - 1] - '0') * 10 + (digits[i] - '0');
			if (pair >= 10 && pair <= 32) {
				ways += prev;
			}
		}
		prev = cur;
		cur = ways % mod;
	}
	return cur;
}
