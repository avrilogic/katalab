#include <string>
#include <vector>

#include <utility>

static void place(std::string &rest, std::size_t depth, std::vector<std::string> &out) {
	if (depth == rest.size()) {
		out.push_back(rest);
		return;
	}
	for (std::size_t i = depth; i < rest.size(); i++) {
		std::swap(rest[depth], rest[i]);
		place(rest, depth + 1, out);
		std::swap(rest[depth], rest[i]);
	}
}

std::vector<std::string> all_orders(std::string letters) {
	std::vector<std::string> out;
	place(letters, 0, out);
	return out;
}
