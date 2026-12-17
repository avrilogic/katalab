#include <string>
#include <vector>

#include <array>

long long longest_fresh(std::string log) {
	std::array<long long, 128> last;
	last.fill(-1);
	long long best = 0, start = 0;
	for (std::size_t i = 0; i < log.size(); i++) {
		auto c = static_cast<std::size_t>(log[i] & 127);
		long long at = static_cast<long long>(i);
		if (last[c] >= start) {
			start = last[c] + 1;
		}
		last[c] = at;
		if (at - start + 1 > best) {
			best = at - start + 1;
		}
	}
	return best;
}
