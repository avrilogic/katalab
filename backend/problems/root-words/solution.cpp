#include <string>
#include <vector>

#include <algorithm>
#include <array>
#include <memory>

struct Stem {
	bool end = false;
	std::array<std::unique_ptr<Stem>, 26> next;
};

std::string shorten(std::vector<std::string> stems, std::string sentence) {
	Stem root;
	for (const auto &s : stems) {
		Stem *n = &root;
		for (char c : s) {
			auto &slot = n->next[static_cast<std::size_t>(c - 'a')];
			if (!slot) {
				slot = std::make_unique<Stem>();
			}
			n = slot.get();
		}
		n->end = true;
	}
	std::string out;
	std::size_t start = 0;
	for (;;) {
		std::size_t end = std::min(sentence.find(' ', start), sentence.size());
		std::size_t keep = end;
		const Stem *n = &root;
		for (std::size_t i = start; i < end && n != nullptr; i++) {
			n = n->next[static_cast<std::size_t>(sentence[i] - 'a')].get();
			if (n != nullptr && n->end) {
				keep = i + 1;
				break;
			}
		}
		out.append(sentence, start, keep - start);
		if (end == sentence.size()) {
			return out;
		}
		out += ' ';
		start = end + 1;
	}
}
