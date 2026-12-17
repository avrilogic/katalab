#include <string>
#include <vector>

bool seats_enough(long long capacity, std::vector<long long> groups, std::vector<long long> boards, std::vector<long long> rides) {
	for (long long b : boards) {
		long long load = 0;
		for (std::size_t i = 0; i < groups.size(); i++) {
			if (boards[i] <= b && b < boards[i] + rides[i]) {
				load += groups[i];
			}
		}
		if (load > capacity) {
			return false;
		}
	}
	return true;
}
