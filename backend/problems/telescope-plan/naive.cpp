#include <string>
#include <vector>

bool all_fit(std::vector<long long> starts, std::vector<long long> lengths) {
	for (std::size_t i = 0; i < starts.size(); i++) {
		for (std::size_t j = i + 1; j < starts.size(); j++) {
			if (starts[i] < starts[j] + lengths[j] && starts[j] < starts[i] + lengths[i]) {
				return false;
			}
		}
	}
	return true;
}
