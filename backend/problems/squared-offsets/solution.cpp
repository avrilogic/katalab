#include <string>
#include <vector>

std::vector<long long> sorted_squares(std::vector<long long> offsets) {
	std::vector<long long> out(offsets.size());
	std::size_t lo = 0, hi = offsets.size();
	for (std::size_t at = out.size(); at > 0; at--) {
		const long long a = offsets[lo] * offsets[lo], b = offsets[hi - 1] * offsets[hi - 1];
		if (a > b) {
			out[at - 1] = a;
			lo++;
		} else {
			out[at - 1] = b;
			hi--;
		}
	}
	return out;
}
