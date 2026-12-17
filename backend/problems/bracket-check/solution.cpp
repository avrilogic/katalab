#include <string>
#include <vector>

bool balanced(std::string code) {
	std::string stack;
	for (char c : code) {
		if (c == '(' || c == '[' || c == '{') {
			stack.push_back(c);
		} else if (c == ')' || c == ']' || c == '}') {
			char want = c == ')' ? '(' : c == ']' ? '[' : '{';
			if (stack.empty() || stack.back() != want) {
				return false;
			}
			stack.pop_back();
		}
	}
	return stack.empty();
}
