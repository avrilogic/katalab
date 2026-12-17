#include <string>
#include <vector>

#include <array>
#include <cstdint>

long long count_snippets(std::string strip) {
	std::vector<std::array<std::uint32_t, 26>> next(1); // suffix trie; 0 is the root
	for (std::size_t i = 0; i < strip.size(); i++) {
		std::uint32_t node = 0;
		for (std::size_t j = i; j < strip.size(); j++) {
			const auto c = static_cast<std::size_t>(strip[j] - 'a');
			if (next[node][c] == 0) {
				next[node][c] = static_cast<std::uint32_t>(next.size());
				next.push_back({});
			}
			node = next[node][c];
		}
	}
	return static_cast<long long>(next.size() - 1);
}
