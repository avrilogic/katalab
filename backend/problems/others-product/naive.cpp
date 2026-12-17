#include <string>
#include <vector>

long long best_bypass(std::vector<long long> gains) {
	std::size_t best = 0;
	long long best_gain = 0;
	for (std::size_t i = 0; i < gains.size(); i++) {
		long long gain = 1;
		for (std::size_t j = 0; j < gains.size(); j++) {
			if (j != i) {
				gain *= gains[j];
			}
		}
		if (i == 0 || gain > best_gain) {
			best = i;
			best_gain = gain;
		}
	}
	return static_cast<long long>(best);
}
