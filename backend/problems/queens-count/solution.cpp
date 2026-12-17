#include <string>
#include <vector>

#include <cstdint>

static long long place(long long row, long long n, std::uint32_t cols, std::uint32_t down, std::uint32_t up) {
	if (row == n) {
		return 1;
	}
	std::uint32_t open = ~(cols | down | up) & ((1u << n) - 1u);
	long long total = 0;
	while (open != 0) {
		std::uint32_t bit = open & (~open + 1u);
		open -= bit;
		total += place(row + 1, n, cols | bit, (down | bit) << 1, (up | bit) >> 1);
	}
	return total;
}

long long peaceful_boards(long long n) {
	return place(0, n, 0, 0, 0);
}
