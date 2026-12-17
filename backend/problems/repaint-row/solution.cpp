#include <string>
#include <vector>

#include <algorithm>
#include <array>

long long longest_repaint(std::string fence, long long k) {
	std::array<long long, 26> count{};
	std::size_t start = 0;
	long long top = 0;
	for (std::size_t end = 0; end < fence.size(); end++) {
		auto c = static_cast<std::size_t>(fence[end] - 'A');
		top = std::max(top, ++count[c]);
		if (static_cast<long long>(end - start + 1) - top > k) {
			count[static_cast<std::size_t>(fence[start] - 'A')]--;
			start++;
		}
	}
	return static_cast<long long>(fence.size() - start);
}
