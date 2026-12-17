#include <string>
#include <vector>

#include <queue>

long long last_block(std::vector<long long> blocks) {
	std::priority_queue<long long> heap(blocks.begin(), blocks.end());
	while (heap.size() > 1) {
		long long a = heap.top();
		heap.pop();
		long long b = heap.top();
		heap.pop();
		if (a != b) {
			heap.push(a - b);
		}
	}
	return heap.empty() ? 0 : heap.top();
}
