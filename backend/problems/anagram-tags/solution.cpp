#include <string>
#include <vector>

#include <array>

bool is_rearrangement(std::string written, std::string printed) {
	std::array<long long, 26> count{};
	for (char c : written) {
		count[static_cast<std::size_t>(c - 'a')]++;
	}
	for (char c : printed) {
		count[static_cast<std::size_t>(c - 'a')]--;
	}
	for (long long n : count) {
		if (n != 0) {
			return false;
		}
	}
	return true;
}
