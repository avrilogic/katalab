#include <string>
#include <vector>

long long best_stretch(std::vector<long long> changes) {
	long long best = changes[0];
	for (std::size_t i = 0; i < changes.size(); i++) {
		long long total = 0;
		for (std::size_t j = i; j < changes.size(); j++) {
			total += changes[j];
			if (total > best) {
				best = total;
			}
		}
	}
	return best;
}
