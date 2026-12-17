#include <string>
#include <vector>

#include <algorithm>

long long rooms_needed(std::vector<std::vector<long long>> bookings) {
	std::vector<std::pair<long long, int>> events;
	for (const auto &b : bookings) {
		events.push_back({b[0], 1});
		events.push_back({b[1], -1});
	}
	std::sort(events.begin(), events.end());
	long long best = 0, running = 0;
	for (auto [at, change] : events) {
		running += change;
		best = std::max(best, running);
	}
	return best;
}
