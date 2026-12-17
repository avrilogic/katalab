#include <string>
#include <vector>

#include <algorithm>

long long neutral_trios(std::vector<long long> charges) {
	std::ranges::sort(charges);
	const std::size_t n = charges.size();
	long long count = 0;
	for (std::size_t i = 0; i < n; i++) {
		if (i > 0 && charges[i] == charges[i - 1]) {
			continue;
		}
		for (std::size_t j = i + 1; j < n; j++) {
			if (j > i + 1 && charges[j] == charges[j - 1]) {
				continue;
			}
			for (std::size_t k = j + 1; k < n; k++) {
				if (k > j + 1 && charges[k] == charges[k - 1]) {
					continue;
				}
				if (charges[i] + charges[j] + charges[k] == 0) {
					count++;
				}
			}
		}
	}
	return count;
}
