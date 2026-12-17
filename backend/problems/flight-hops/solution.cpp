#include <string>
#include <vector>

#include <limits>
#include <utility>

long long cheapest_trip(long long n, std::vector<std::vector<long long>> flights, long long origin, long long target, long long stops) {
	const long long none = std::numeric_limits<long long>::max();
	std::vector<long long> price(static_cast<std::size_t>(n), none);
	price[static_cast<std::size_t>(origin)] = 0;
	for (long long round = 0; round <= stops; round++) {
		std::vector<long long> next = price;
		for (const auto &f : flights) {
			long long from = price[static_cast<std::size_t>(f[0])];
			long long &to = next[static_cast<std::size_t>(f[1])];
			if (from != none && from + f[2] < to) {
				to = from + f[2];
			}
		}
		price = std::move(next);
	}
	long long cheapest = price[static_cast<std::size_t>(target)];
	return cheapest == none ? -1 : cheapest;
}
