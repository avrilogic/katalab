#include <string>
#include <vector>

#include <algorithm>

long long shared_minutes(std::vector<std::vector<long long>> first, std::vector<std::vector<long long>> second) {
	std::size_t i = 0, j = 0;
	long long total = 0;
	while (i < first.size() && j < second.size()) {
		long long start = std::max(first[i][0], second[j][0]);
		long long end = std::min(first[i][1], second[j][1]);
		total += std::max(end - start, 0LL);
		if (first[i][1] < second[j][1]) {
			i++;
		} else {
			j++;
		}
	}
	return total;
}
