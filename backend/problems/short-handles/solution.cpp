#include <string>
#include <vector>

#include <array>
#include <memory>

namespace {

struct Node {
	long long count = 0;
	std::array<std::unique_ptr<Node>, 26> next;
};

} // namespace

std::vector<long long> mention_lengths(std::vector<std::string> names) {
	Node root;
	for (const auto &name : names) {
		Node *n = &root;
		for (char c : name) {
			auto &slot = n->next[static_cast<std::size_t>(c - 'a')];
			if (!slot) {
				slot = std::make_unique<Node>();
			}
			n = slot.get();
			n->count++;
		}
	}
	std::vector<long long> out;
	for (const auto &name : names) {
		const Node *n = &root;
		long long length = 0;
		for (char c : name) {
			n = n->next[static_cast<std::size_t>(c - 'a')].get();
			length++;
			if (n->count == 1) {
				break;
			}
		}
		out.push_back(length);
	}
	return out;
}
