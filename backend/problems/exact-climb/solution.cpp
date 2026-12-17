#include <string>
#include <vector>

#include <unordered_map>

long long count_stretches(std::vector<long long> changes, long long gain) {
	std::unordered_map<long long, long long> seen{{0, 1}};
	long long sum = 0, total = 0;
	for (long long c : changes) {
		sum += c;
		if (auto it = seen.find(sum - gain); it != seen.end()) {
			total += it->second;
		}
		seen[sum]++;
	}
	return total;
}
