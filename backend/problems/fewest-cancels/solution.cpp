#include <string>
#include <vector>

#include <algorithm>
#include <limits>

long long fewest_cancellations(std::vector<std::vector<long long>> bookings) {
	std::ranges::sort(bookings, {}, [](const std::vector<long long> &b) { return b[1]; });
	long long kept = 0, end = std::numeric_limits<long long>::min();
	for (const auto &b : bookings) {
		if (b[0] >= end) {
			kept++;
			end = b[1];
		}
	}
	return static_cast<long long>(bookings.size()) - kept;
}
