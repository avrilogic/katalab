#include <string>
#include <vector>

#include <algorithm>

long long widest_tank(std::vector<long long> walls) {
	if (walls.size() < 2) {
		return 0;
	}
	long long best = 0;
	std::size_t i = 0, j = walls.size() - 1;
	while (i < j) {
		best = std::max(best, static_cast<long long>(j - i) * std::min(walls[i], walls[j]));
		if (walls[i] < walls[j]) {
			i++;
		} else {
			j--;
		}
	}
	return best;
}
