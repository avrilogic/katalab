#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <utility>

long long convoys(long long finish, std::vector<long long> starts, std::vector<long long> speeds) {
	std::vector<std::pair<long long, long long>> riders;
	for (std::size_t i = 0; i < starts.size(); i++) {
		riders.emplace_back(starts[i], speeds[i]);
	}
	std::ranges::sort(riders, std::greater{});
	long long count = 0;
	std::pair<long long, long long> lead{0, 0};
	for (const auto &[start, speed] : riders) {
		// Later than the convoy in front, compared as fractions.
		if (count == 0 || (finish - start) * lead.second > (finish - lead.first) * speed) {
			count++;
			lead = {start, speed};
		}
	}
	return count;
}
