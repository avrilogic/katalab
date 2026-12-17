#include <string>
#include <vector>

static void extend(long long n, long long opened, long long closed, std::string &chars, std::vector<std::string> &out) {
	if (closed == n) {
		out.push_back(chars);
		return;
	}
	if (opened < n) {
		chars.push_back('(');
		extend(n, opened + 1, closed, chars, out);
		chars.pop_back();
	}
	if (closed < opened) {
		chars.push_back(')');
		extend(n, opened, closed + 1, chars, out);
		chars.pop_back();
	}
}

std::vector<std::string> nested_strings(long long n) {
	std::vector<std::string> out;
	std::string chars;
	extend(n, 0, 0, chars, out);
	return out;
}
