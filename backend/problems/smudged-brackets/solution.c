#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool could_balance(const char *line) {
	int64_t low = 0, high = 0;
	for (const char *p = line; *p != '\0'; p++) {
		if (*p == '(') {
			low++;
			high++;
		} else if (*p == ')') {
			low--;
			high--;
		} else {
			low--;
			high++;
		}
		if (high < 0) {
			return false;
		}
		if (low < 0) {
			low = 0;
		}
	}
	return low == 0;
}
