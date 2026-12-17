#include <string>
#include <vector>

long long reverse_bits(long long n) {
	unsigned long long in = static_cast<unsigned long long>(n), result = 0;
	for (int i = 0; i < 32; i++) {
		result = (result << 1) | (in & 1);
		in >>= 1;
	}
	return static_cast<long long>(result);
}
