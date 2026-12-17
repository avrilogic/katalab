#include <string>
#include <vector>

long long start_station(std::vector<long long> charge, std::vector<long long> drain) {
	long long total = 0, tank = 0, start = 0;
	for (std::size_t i = 0; i < charge.size(); i++) {
		total += charge[i] - drain[i];
		tank += charge[i] - drain[i];
		if (tank < 0) {
			start = static_cast<long long>(i) + 1;
			tank = 0;
		}
	}
	return total < 0 ? -1 : start;
}
