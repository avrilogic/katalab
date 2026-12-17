#include <string>
#include <vector>

#include <algorithm>
#include <utility>

bool seats_enough(long long capacity, std::vector<long long> groups, std::vector<long long> boards, std::vector<long long> rides) {
	// {marker, change}: at equal markers the leaving come first.
	std::vector<std::pair<long long, long long>> events;
	for (std::size_t i = 0; i < groups.size(); i++) {
		events.push_back({boards[i], groups[i]});
		events.push_back({boards[i] + rides[i], -groups[i]});
	}
	std::sort(events.begin(), events.end());
	long long load = 0;
	for (const auto &event : events) {
		load += event.second;
		if (load > capacity) {
			return false;
		}
	}
	return true;
}
