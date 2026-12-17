#include <string>
#include <vector>

#include <array>

bool hides_shuffle(std::string word, std::string message) {
	const std::size_t m = word.size(), n = message.size();
	if (m > n) {
		return false;
	}
	std::array<int, 26> need{}, have{};
	for (char c : word) {
		need[static_cast<std::size_t>(c - 'a')]++;
	}
	for (std::size_t i = 0; i < n; i++) {
		have[static_cast<std::size_t>(message[i] - 'a')]++;
		if (i >= m) {
			have[static_cast<std::size_t>(message[i - m] - 'a')]--;
		}
		if (i + 1 >= m && have == need) {
			return true;
		}
	}
	return false;
}
