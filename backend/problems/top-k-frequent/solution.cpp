#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <unordered_map>
#include <utility>

std::vector<long long> most_requested(std::vector<long long> requests, long long k) {
	std::unordered_map<long long, long long> count;
	for (long long r : requests) {
		count[r]++;
	}
	std::vector<std::pair<long long, long long>> songs(count.begin(), count.end());
	std::ranges::sort(songs, std::greater{}, &std::pair<long long, long long>::second);
	std::vector<long long> out;
	for (std::size_t i = 0; i < static_cast<std::size_t>(k); i++) {
		out.push_back(songs[i].first);
	}
	return out;
}
