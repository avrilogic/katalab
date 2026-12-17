#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t count_stretches(const int64_t *changes, size_t changes_len, int64_t gain) {
	int64_t total = 0;
	for (size_t i = 0; i < changes_len; i++) {
		int64_t sum = 0;
		for (size_t j = i; j < changes_len; j++) {
			sum += changes[j];
			if (sum == gain) {
				total++;
			}
		}
	}
	return total;
}
