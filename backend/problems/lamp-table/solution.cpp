#include <string>
#include <vector>

std::vector<long long> lamp_table(long long n) {
	std::vector<long long> counts(static_cast<std::size_t>(n) + 1);
	for (std::size_t i = 1; i < counts.size(); i++) {
		counts[i] = counts[i >> 1] + static_cast<long long>(i & 1);
	}
	return counts;
}
