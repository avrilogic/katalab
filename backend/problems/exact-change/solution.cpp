#include <string>
#include <vector>

#include <algorithm>
#include <functional>

long long change_ways(std::vector<long long> coins, long long amount) {
	std::sort(coins.begin(), coins.end(), std::greater<long long>());
	std::function<long long(std::size_t, long long)> ways = [&](std::size_t i, long long left) -> long long {
		if (left == 0) {
			return 1;
		}
		if (left < 0 || i == coins.size()) {
			return 0;
		}
		return ways(i + 1, left - coins[i]) + ways(i + 1, left);
	};
	return ways(0, amount);
}
