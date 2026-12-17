#include <string>
#include <vector>

std::vector<long long> tour_order(std::vector<std::vector<long long>> cases) {
	std::vector<long long> out;
	if (cases.empty()) {
		return out;
	}
	// Signed borders: right and bottom may drop below 0.
	long long top = 0, bottom = static_cast<long long>(cases.size()) - 1;
	long long left = 0, right = static_cast<long long>(cases[0].size()) - 1;
	auto at = [&](long long r, long long c) { return cases[static_cast<std::size_t>(r)][static_cast<std::size_t>(c)]; };
	while (top <= bottom && left <= right) {
		for (long long c = left; c <= right; c++) {
			out.push_back(at(top, c));
		}
		top++;
		for (long long r = top; r <= bottom; r++) {
			out.push_back(at(r, right));
		}
		right--;
		if (top <= bottom) {
			for (long long c = right; c >= left; c--) {
				out.push_back(at(bottom, c));
			}
			bottom--;
		}
		if (left <= right) {
			for (long long r = bottom; r >= top; r--) {
				out.push_back(at(r, left));
			}
			left++;
		}
	}
	return out;
}
