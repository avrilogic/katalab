#include <string>
#include <vector>

#include <array>

static const std::array<std::string, 10> letters = {"", "ae", "bcd", "fgh", "io", "jkl", "mn", "pqr", "stu", "vwxyz"};

static void spell(const std::string &digits, std::string &word, std::vector<std::string> &out) {
	if (word.size() == digits.size()) {
		out.push_back(word);
		return;
	}
	for (char c : letters[static_cast<std::size_t>(digits[word.size()] - '0')]) {
		word.push_back(c);
		spell(digits, word, out);
		word.pop_back();
	}
}

std::vector<std::string> pager_words(std::string digits) {
	std::vector<std::string> out;
	std::string word;
	if (!digits.empty()) {
		spell(digits, word, out);
	}
	return out;
}
