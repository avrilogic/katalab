#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t missing_ticket(const int64_t *tickets, size_t tickets_len) {
	int64_t x = (int64_t)tickets_len;
	for (size_t i = 0; i < tickets_len; i++) {
		x ^= (int64_t)i ^ tickets[i];
	}
	return x;
}
