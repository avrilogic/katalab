#include <string>
#include <vector>

#include <algorithm>
#include <numeric>

static std::size_t root(std::vector<std::size_t> &parent, std::size_t x) {
	while (parent[x] != x) {
		parent[x] = parent[parent[x]];
		x = parent[x];
	}
	return x;
}

long long cheapest_network(long long n, std::vector<std::vector<long long>> cables) {
	std::vector<std::size_t> parent(static_cast<std::size_t>(n));
	std::iota(parent.begin(), parent.end(), std::size_t{0});
	std::ranges::sort(cables, {}, [](const std::vector<long long> &c) { return c[2]; });
	long long total = 0, links = 0;
	for (const auto &c : cables) {
		std::size_t a = root(parent, static_cast<std::size_t>(c[0])), b = root(parent, static_cast<std::size_t>(c[1]));
		if (a != b) {
			parent[a] = b;
			total += c[2];
			links++;
		}
	}
	return links == n - 1 ? total : -1;
}
