#include <string>
#include <vector>

std::vector<long long> days_until_warmer(std::vector<long long> temps) {
	std::vector<long long> out(temps.size(), 0);
	std::vector<std::size_t> waiting;
	for (std::size_t i = 0; i < temps.size(); i++) {
		while (!waiting.empty() && temps[waiting.back()] < temps[i]) {
			out[waiting.back()] = static_cast<long long>(i - waiting.back());
			waiting.pop_back();
		}
		waiting.push_back(i);
	}
	return out;
}
