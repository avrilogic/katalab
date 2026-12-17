#include <string>
#include <vector>

#include <numeric>

bool even_loads(std::vector<long long> crates) {
	const long long total = std::accumulate(crates.begin(), crates.end(), 0LL);
	if (total % 2 != 0) {
		return false;
	}
	const long long half = total / 2;
	std::vector<bool> reach(static_cast<std::size_t>(half) + 1, false);
	reach[0] = true;
	for (long long w : crates) {
		for (long long s = half; s >= w; s--) {
			if (reach[static_cast<std::size_t>(s - w)]) {
				reach[static_cast<std::size_t>(s)] = true;
			}
		}
	}
	return reach[static_cast<std::size_t>(half)];
}
