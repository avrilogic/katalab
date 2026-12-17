#include <string>
#include <vector>

#include <functional>
#include <queue>

long long median_total(std::vector<long long> guesses) {
	std::priority_queue<long long> low;                                           // lower half, largest on top
	std::priority_queue<long long, std::vector<long long>, std::greater<>> high; // upper half, smallest on top
	long long total = 0;
	for (long long g : guesses) {
		if (low.empty() || g <= low.top()) {
			low.push(g);
		} else {
			high.push(g);
		}
		if (low.size() > high.size() + 1) {
			high.push(low.top());
			low.pop();
		} else if (high.size() > low.size()) {
			low.push(high.top());
			high.pop();
		}
		total += low.top();
	}
	return total;
}
