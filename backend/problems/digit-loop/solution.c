#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static int64_t step(int64_t x) {
	int64_t s = 0;
	for (; x > 0; x /= 10) {
		s += (x % 10) * (x % 10);
	}
	return s;
}

bool settles(int64_t n) {
	int64_t slow = n, fast = step(n);
	while (fast != 1 && slow != fast) {
		slow = step(slow);
		fast = step(step(fast));
	}
	return fast == 1;
}
