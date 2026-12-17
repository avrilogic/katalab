#include <string>
#include <vector>

#include <algorithm>
#include <functional>
#include <queue>

long long slowest_signal(long long n, std::vector<std::vector<long long>> wires, long long start) {
	const auto boxes = static_cast<std::size_t>(n);
	std::vector<std::vector<std::pair<std::size_t, long long>>> out(boxes);
	for (const auto &w : wires) {
		out[static_cast<std::size_t>(w[0])].push_back({static_cast<std::size_t>(w[1]), w[2]});
	}
	std::vector<long long> heard(boxes, -1);
	using Item = std::pair<long long, std::size_t>;
	std::priority_queue<Item, std::vector<Item>, std::greater<Item>> queue;
	queue.push({0, static_cast<std::size_t>(start)});
	while (!queue.empty()) {
		auto [t, b] = queue.top();
		queue.pop();
		if (heard[b] >= 0) {
			continue;
		}
		heard[b] = t;
		for (auto [next, ms] : out[b]) {
			if (heard[next] < 0) {
				queue.push({t + ms, next});
			}
		}
	}
	if (std::find(heard.begin(), heard.end(), -1) != heard.end()) {
		return -1;
	}
	return *std::max_element(heard.begin(), heard.end());
}
