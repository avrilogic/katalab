#include <string>
#include <vector>

#include <algorithm>

long long median_total(std::vector<long long> guesses) {
	long long total = 0;
	for (std::size_t m = 1; m <= guesses.size(); m++) {
		std::vector<long long> sorted(guesses.begin(), guesses.begin() + static_cast<std::ptrdiff_t>(m));
		std::sort(sorted.begin(), sorted.end());
		total += sorted[(m - 1) / 2];
	}
	return total;
}
