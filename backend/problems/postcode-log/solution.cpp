#include <string>
#include <vector>

std::vector<long long> distinct_codes(std::vector<long long> codes) {
	std::size_t k = 0;
	for (std::size_t i = 0; i < codes.size(); i++) {
		if (k == 0 || codes[i] != codes[k - 1]) {
			codes[k++] = codes[i];
		}
	}
	codes.resize(k);
	return codes;
}
