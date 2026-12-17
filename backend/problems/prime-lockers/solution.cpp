#include <string>
#include <vector>

long long prime_lockers(long long n) {
	if (n < 3) {
		return 0;
	}
	const auto size = static_cast<std::size_t>(n);
	std::vector<char> composite(size);
	long long count = 0;
	for (std::size_t p = 2; p < size; p++) {
		if (composite[p]) {
			continue;
		}
		count++;
		for (std::size_t m = p * p; m < size; m += p) {
			composite[m] = 1;
		}
	}
	return count;
}
