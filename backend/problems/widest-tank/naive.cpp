#include <string>
#include <vector>

#include <algorithm>

long long widest_tank(std::vector<long long> walls) {
	long long best = 0;
	for (std::size_t i = 0; i < walls.size(); i++) {
		for (std::size_t j = i + 1; j < walls.size(); j++) {
			best = std::max(best, static_cast<long long>(j - i) * std::min(walls[i], walls[j]));
		}
	}
	return best;
}
