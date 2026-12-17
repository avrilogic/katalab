#include <string>
#include <vector>

static long long step(long long x) {
	long long s = 0;
	for (; x > 0; x /= 10) {
		s += (x % 10) * (x % 10);
	}
	return s;
}

bool settles(long long n) {
	long long slow = n, fast = step(n);
	while (fast != 1 && slow != fast) {
		slow = step(slow);
		fast = step(step(fast));
	}
	return fast == 1;
}
