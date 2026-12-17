#include <string>
#include <vector>

#include <algorithm>
#include <array>

std::vector<long long> cut_train(std::string wagons) {
	std::array<std::size_t, 256> last{};
	for (std::size_t i = 0; i < wagons.size(); i++) {
		last[static_cast<unsigned char>(wagons[i])] = i;
	}
	std::vector<long long> parts;
	std::size_t start = 0, end = 0;
	for (std::size_t i = 0; i < wagons.size(); i++) {
		end = std::max(end, last[static_cast<unsigned char>(wagons[i])]);
		if (i == end) {
			parts.push_back(static_cast<long long>(end - start + 1));
			start = i + 1;
		}
	}
	return parts;
}
