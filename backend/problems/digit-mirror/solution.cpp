#include <string>
#include <vector>

#include <cstdint>

long long reverse_digits(long long x) {
	long long rest = x < 0 ? -x : x, result = 0;
	while (rest > 0) {
		result = result * 10 + rest % 10;
		rest /= 10;
	}
	if (x < 0) {
		result = -result;
	}
	return result < INT32_MIN || result > INT32_MAX ? 0 : result;
}
