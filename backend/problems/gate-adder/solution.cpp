#include <string>
#include <vector>

long long gate_add(long long a, long long b) {
	// Unsigned, so that the carries may run out at the top.
	auto x = static_cast<unsigned long long>(a), y = static_cast<unsigned long long>(b);
	while (y != 0) {
		unsigned long long carry = (x & y) << 1;
		x ^= y;
		y = carry;
	}
	return static_cast<long long>(x);
}
