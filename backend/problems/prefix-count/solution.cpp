#include <string>
#include <vector>

#include <array>
#include <memory>

struct Node {
	long long count = 0;
	std::array<std::unique_ptr<Node>, 26> next;
};

std::vector<long long> count_prefixes(std::vector<std::string> words, std::vector<std::string> prefixes) {
	Node root;
	for (const auto &w : words) {
		Node *n = &root;
		for (char c : w) {
			auto &slot = n->next[static_cast<std::size_t>(c - 'a')];
			if (!slot) {
				slot = std::make_unique<Node>();
			}
			n = slot.get();
			n->count++;
		}
	}
	std::vector<long long> out;
	for (const auto &p : prefixes) {
		if (p.empty()) {
			out.push_back(static_cast<long long>(words.size()));
			continue;
		}
		const Node *n = &root;
		for (char c : p) {
			n = n->next[static_cast<std::size_t>(c - 'a')].get();
			if (n == nullptr) {
				break;
			}
		}
		out.push_back(n == nullptr ? 0 : n->count);
	}
	return out;
}
