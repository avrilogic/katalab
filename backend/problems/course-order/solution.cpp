#include <string>
#include <vector>

bool can_plan(long long n, std::vector<std::vector<long long>> needs) {
	const auto count = static_cast<std::size_t>(n);
	std::vector<std::vector<std::size_t>> unlocks(count);
	std::vector<std::size_t> open(count, 0);
	for (const auto &need : needs) {
		auto course = static_cast<std::size_t>(need[0]);
		unlocks[static_cast<std::size_t>(need[1])].push_back(course);
		open[course]++;
	}
	std::vector<std::size_t> ready;
	for (std::size_t i = 0; i < count; i++) {
		if (open[i] == 0) {
			ready.push_back(i);
		}
	}
	std::size_t taken = 0;
	while (!ready.empty()) {
		std::size_t done = ready.back();
		ready.pop_back();
		taken++;
		for (std::size_t next : unlocks[done]) {
			if (--open[next] == 0) {
				ready.push_back(next);
			}
		}
	}
	return taken == count;
}
