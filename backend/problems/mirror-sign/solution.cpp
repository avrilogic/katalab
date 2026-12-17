#include <string>
#include <vector>

#include <cctype>

bool is_mirror(std::string text) {
	if (text.empty()) {
		return true;
	}
	std::size_t i = 0, j = text.size() - 1;
	while (i < j) {
		unsigned char a = static_cast<unsigned char>(text[i]), b = static_cast<unsigned char>(text[j]);
		if (!std::isalnum(a)) {
			i++;
		} else if (!std::isalnum(b)) {
			j--;
		} else if (std::tolower(a) != std::tolower(b)) {
			return false;
		} else {
			i++;
			j--;
		}
	}
	return true;
}
