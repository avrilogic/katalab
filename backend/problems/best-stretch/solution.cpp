#include <string>
#include <vector>

#include <algorithm>

long long best_stretch(std::vector<long long> changes) {
	long long best = changes[0], cur = changes[0];
	for (std::size_t i = 1; i < changes.size(); i++) {
		cur = std::max(changes[i], cur + changes[i]);
		best = std::max(best, cur);
	}
	return best;
}
