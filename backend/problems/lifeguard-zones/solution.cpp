#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <queue>
#include <utility>

long long narrowest_total(std::vector<long long> starts, std::vector<long long> widths, std::vector<long long> swimmers) {
	std::vector<std::pair<long long, long long>> zones;
	for (std::size_t i = 0; i < starts.size(); i++) {
		zones.push_back({starts[i], widths[i]});
	}
	std::sort(zones.begin(), zones.end());
	std::sort(swimmers.begin(), swimmers.end());
	// {width, end}, the narrowest on top.
	std::priority_queue<std::pair<long long, long long>, std::vector<std::pair<long long, long long>>, std::greater<>> heap;
	std::size_t i = 0;
	long long total = 0;
	for (long long q : swimmers) {
		for (; i < zones.size() && zones[i].first <= q; i++) {
			heap.push({zones[i].second, zones[i].first + zones[i].second - 1});
		}
		while (!heap.empty() && heap.top().second < q) {
			heap.pop();
		}
		total += heap.empty() ? -1 : heap.top().first;
	}
	return total;
}
