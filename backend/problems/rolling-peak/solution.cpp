#include <string>
#include <vector>

#include <deque>

std::vector<long long> window_peaks(std::vector<long long> waves, long long k) {
	const auto span = static_cast<std::size_t>(k);
	std::vector<long long> out;
	std::deque<std::size_t> window;
	for (std::size_t i = 0; i < waves.size(); i++) {
		while (!window.empty() && waves[window.back()] <= waves[i]) {
			window.pop_back();
		}
		window.push_back(i);
		if (window.front() + span <= i) {
			window.pop_front();
		}
		if (i + 1 >= span) {
			out.push_back(waves[window.front()]);
		}
	}
	return out;
}
