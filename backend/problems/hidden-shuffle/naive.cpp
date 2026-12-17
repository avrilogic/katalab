#include <string>
#include <vector>

#include <algorithm>

bool hides_shuffle(std::string word, std::string message) {
	std::sort(word.begin(), word.end());
	for (std::size_t i = 0; i + word.size() <= message.size(); i++) {
		std::string part = message.substr(i, word.size());
		std::sort(part.begin(), part.end());
		if (part == word) {
			return true;
		}
	}
	return false;
}
