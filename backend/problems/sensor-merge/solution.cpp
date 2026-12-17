#include <string>
#include <vector>

#include <functional>
#include <queue>
#include <tuple>

std::vector<long long> merge_logs(std::vector<std::vector<long long>> logs) {
	using Head = std::tuple<long long, std::size_t, std::size_t>; // time, log, position
	std::priority_queue<Head, std::vector<Head>, std::greater<>> heap;
	for (std::size_t r = 0; r < logs.size(); r++) {
		if (!logs[r].empty()) {
			heap.emplace(logs[r][0], r, 0);
		}
	}
	std::vector<long long> out;
	while (!heap.empty()) {
		auto [time, log, at] = heap.top();
		heap.pop();
		out.push_back(time);
		if (at + 1 < logs[log].size()) {
			heap.emplace(logs[log][at + 1], log, at + 1);
		}
	}
	return out;
}
