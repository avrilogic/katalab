#include <string>
#include <vector>

#include <algorithm>

long long neutral_trios(std::vector<long long> charges) {
	std::ranges::sort(charges);
	const std::size_t n = charges.size();
	long long count = 0;
	for (std::size_t i = 0; i + 2 < n; i++) {
		if (i > 0 && charges[i] == charges[i - 1]) {
			continue;
		}
		std::size_t lo = i + 1, hi = n - 1;
		while (lo < hi) {
			const long long sum = charges[i] + charges[lo] + charges[hi];
			if (sum < 0) {
				lo++;
			} else if (sum > 0) {
				hi--;
			} else {
				count++;
				lo++;
				while (lo < hi && charges[lo] == charges[lo - 1]) {
					lo++;
				}
				hi--;
			}
		}
	}
	return count;
}
