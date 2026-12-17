#include <string>
#include <vector>

#include <algorithm>

long long widest_xor(std::vector<long long> seeds) {
	long long best = 0;
	for (std::size_t i = 0; i < seeds.size(); i++) {
		for (std::size_t j = i + 1; j < seeds.size(); j++) {
			best = std::max(best, seeds[i] ^ seeds[j]);
		}
	}
	return best;
}
