#include <string>
#include <vector>

#include <algorithm>

long long largest_banner(std::vector<long long> heights) {
	heights.push_back(0);
	std::vector<std::size_t> stack;
	long long best = 0;
	for (std::size_t i = 0; i < heights.size(); i++) {
		while (!stack.empty() && heights[stack.back()] >= heights[i]) {
			const long long height = heights[stack.back()];
			stack.pop_back();
			const std::size_t left = stack.empty() ? 0 : stack.back() + 1;
			best = std::max(best, height * static_cast<long long>(i - left));
		}
		stack.push_back(i);
	}
	return best;
}
