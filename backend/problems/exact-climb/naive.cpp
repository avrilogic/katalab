#include <string>
#include <vector>

long long count_stretches(std::vector<long long> changes, long long gain) {
	long long total = 0;
	for (std::size_t i = 0; i < changes.size(); i++) {
		long long sum = 0;
		for (std::size_t j = i; j < changes.size(); j++) {
			sum += changes[j];
			if (sum == gain) {
				total++;
			}
		}
	}
	return total;
}
