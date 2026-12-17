#include <string>
#include <vector>

#include <functional>
#include <queue>

long long kth_loudest(std::vector<long long> levels, long long k) {
	std::priority_queue<long long, std::vector<long long>, std::greater<long long>> heap;
	for (long long v : levels) {
		heap.push(v);
		if (static_cast<long long>(heap.size()) > k) {
			heap.pop();
		}
	}
	return heap.top();
}
