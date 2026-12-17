#include <string>
#include <vector>

#include <array>
#include <queue>

long long fewest_slots(std::string jobs, long long gap) {
	std::array<long long, 26> count{};
	for (char j : jobs) {
		count[static_cast<std::size_t>(j - 'A')]++;
	}
	std::priority_queue<long long> heap;
	for (long long c : count) {
		if (c > 0) {
			heap.push(c);
		}
	}
	long long slots = 0;
	while (!heap.empty()) {
		std::vector<long long> taken;
		for (long long i = 0; i <= gap && !heap.empty(); i++) {
			taken.push_back(heap.top());
			heap.pop();
		}
		for (long long c : taken) {
			if (c > 1) {
				heap.push(c - 1);
			}
		}
		slots += heap.empty() ? static_cast<long long>(taken.size()) : gap + 1;
	}
	return slots;
}
