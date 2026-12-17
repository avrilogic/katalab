#include <string>
#include <vector>

long long shortest_shift(long long target, std::vector<long long> loads) {
	std::size_t best = 0;
	for (std::size_t i = 0; i < loads.size(); i++) {
		long long total = 0;
		for (std::size_t j = i; j < loads.size(); j++) {
			total += loads[j];
			if (total >= target) {
				if (best == 0 || j - i + 1 < best) {
					best = j - i + 1;
				}
				break;
			}
		}
	}
	return static_cast<long long>(best);
}
