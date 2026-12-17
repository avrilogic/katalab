#include <string>
#include <vector>

#include <functional>
#include <queue>

long long splice_cost(std::vector<long long> ropes) {
	std::priority_queue<long long, std::vector<long long>, std::greater<>> heap(std::greater<>{}, std::move(ropes));
	long long cost = 0;
	while (heap.size() > 1) {
		long long a = heap.top();
		heap.pop();
		long long b = heap.top();
		heap.pop();
		cost += a + b;
		heap.push(a + b);
	}
	return cost;
}
