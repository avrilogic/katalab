#include <string>
#include <vector>

#include <numeric>

bool is_tree(long long n, std::vector<std::vector<long long>> pipes) {
	const auto tanks = static_cast<std::size_t>(n);
	if (pipes.size() + 1 != tanks) {
		return false;
	}
	std::vector<std::size_t> leader(tanks);
	std::iota(leader.begin(), leader.end(), std::size_t{0});
	auto find = [&](std::size_t x) {
		while (leader[x] != x) {
			leader[x] = leader[leader[x]];
			x = leader[x];
		}
		return x;
	};
	for (const auto &p : pipes) {
		const std::size_t a = find(static_cast<std::size_t>(p[0])), b = find(static_cast<std::size_t>(p[1]));
		if (a == b) {
			return false;
		}
		leader[a] = b;
	}
	return true;
}
