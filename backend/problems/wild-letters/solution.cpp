#include <string>
#include <vector>

#include <array>
#include <memory>

namespace {

struct Node {
	bool end = false;
	std::array<std::unique_ptr<Node>, 26> next;
};

bool fits(const Node *n, const std::string &p, std::size_t i) {
	if (n == nullptr) {
		return false;
	}
	if (i == p.size()) {
		return n->end;
	}
	if (p[i] != '.') {
		return fits(n->next[static_cast<std::size_t>(p[i] - 'a')].get(), p, i + 1);
	}
	for (const auto &child : n->next) {
		if (fits(child.get(), p, i + 1)) {
			return true;
		}
	}
	return false;
}

} // namespace

std::vector<long long> pattern_hits(std::vector<std::string> words, std::vector<std::string> patterns) {
	Node root;
	for (const auto &w : words) {
		Node *n = &root;
		for (char c : w) {
			auto &slot = n->next[static_cast<std::size_t>(c - 'a')];
			if (!slot) {
				slot = std::make_unique<Node>();
			}
			n = slot.get();
		}
		n->end = true;
	}
	std::vector<long long> out;
	for (const auto &p : patterns) {
		out.push_back(fits(&root, p, 0) ? 1 : 0);
	}
	return out;
}
