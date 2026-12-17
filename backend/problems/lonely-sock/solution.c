#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t lonely_sock(const int64_t *socks, size_t socks_len) {
	int64_t x = 0;
	for (size_t i = 0; i < socks_len; i++) {
		x ^= socks[i];
	}
	return x;
}
