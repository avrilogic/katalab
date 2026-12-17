#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Weights are at most 1,000: count them, and take from the top. */
int64_t last_block(const int64_t *blocks, size_t blocks_len) {
	int64_t count[1001] = {0};
	for (size_t i = 0; i < blocks_len; i++) {
		count[blocks[i]]++;
	}
	int64_t top = 1000;
	for (;;) {
		while (top > 0 && count[top] == 0) {
			top--;
		}
		if (top == 0) {
			return 0;
		}
		count[top]--;
		int64_t a = top, b = top;
		while (b > 0 && count[b] == 0) {
			b--;
		}
		if (b == 0) {
			return a;
		}
		count[b]--;
		if (a != b) {
			count[a - b]++;
		}
	}
}
