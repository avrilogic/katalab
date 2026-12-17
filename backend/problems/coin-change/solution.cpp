#include <string>
#include <vector>

long long fewest_coins(std::vector<long long> coins, long long amount) {
	const long long none = amount + 1;
	std::vector<long long> fewest(static_cast<std::size_t>(amount) + 1, none);
	fewest[0] = 0;
	for (std::size_t a = 1; a < fewest.size(); a++) {
		for (long long coin : coins) {
			auto c = static_cast<std::size_t>(coin);
			if (c <= a && fewest[a - c] + 1 < fewest[a]) {
				fewest[a] = fewest[a - c] + 1;
			}
		}
	}
	return fewest.back() == none ? -1 : fewest.back();
}
