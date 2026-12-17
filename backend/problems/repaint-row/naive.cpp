#include <string>
#include <vector>

#include <algorithm>
#include <array>

long long longest_repaint(std::string fence, long long k) {
	long long best = 0;
	for (std::size_t start = 0; start < fence.size(); start++) {
		std::array<long long, 26> count{};
		long long top = 0;
		for (std::size_t end = start; end < fence.size(); end++) {
			auto c = static_cast<std::size_t>(fence[end] - 'A');
			top = std::max(top, ++count[c]);
			long long length = static_cast<long long>(end - start + 1);
			if (length - top <= k) {
				best = std::max(best, length);
			}
		}
	}
	return best;
}
