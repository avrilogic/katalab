#include <string>
#include <vector>

#include <algorithm>
#include <queue>
#include <utility>

std::vector<long long> nearest_scooters(std::vector<long long> xs, std::vector<long long> ys, long long k) {
	std::priority_queue<std::pair<long long, long long>> heap; // the worst pick on top
	for (std::size_t i = 0; i < xs.size(); i++) {
		heap.push({xs[i] * xs[i] + ys[i] * ys[i], static_cast<long long>(i)});
		if (static_cast<long long>(heap.size()) > k) {
			heap.pop();
		}
	}
	std::vector<long long> out;
	for (; !heap.empty(); heap.pop()) {
		out.push_back(heap.top().second);
	}
	std::sort(out.begin(), out.end());
	return out;
}
