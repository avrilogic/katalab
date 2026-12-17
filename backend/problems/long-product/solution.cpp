#include <string>
#include <vector>

std::string paper_multiply(std::string a, std::string b) {
	std::vector<int> digits(a.size() + b.size());
	for (std::size_t i = a.size(); i-- > 0;) {
		for (std::size_t j = b.size(); j-- > 0;) {
			int total = digits[i + j + 1] + (a[i] - '0') * (b[j] - '0');
			digits[i + j + 1] = total % 10;
			digits[i + j] += total / 10;
		}
	}
	std::string text;
	for (int d : digits) {
		if (!text.empty() || d != 0) {
			text += static_cast<char>('0' + d);
		}
	}
	return text.empty() ? "0" : text;
}
