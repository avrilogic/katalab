#include <string>
#include <vector>

#include <array>

namespace {

struct Hunt {
	std::vector<std::string> grid;
	std::vector<std::array<std::size_t, 26>> next{{}}; // trie; 0 is the root and means "no child"
	std::vector<bool> reached = {false};               // the prefix of this node occurs in the grid

	void walk(std::size_t r, std::size_t c, std::size_t node) {
		if (r >= grid.size() || c >= grid[r].size() || grid[r][c] == '#') {
			return;
		}
		const char letter = grid[r][c];
		const std::size_t child = next[node][static_cast<std::size_t>(letter - 'a')];
		if (child == 0) {
			return;
		}
		reached[child] = true;
		grid[r][c] = '#'; // on the current path
		walk(r + 1, c, child);
		walk(r - 1, c, child); // wraps around and is then out of the grid
		walk(r, c + 1, child);
		walk(r, c - 1, child);
		grid[r][c] = letter;
	}
};

} // namespace

std::vector<long long> found_words(std::vector<std::string> grid, std::vector<std::string> words) {
	Hunt h{std::move(grid)};
	std::vector<std::size_t> ends;
	for (const auto &w : words) {
		std::size_t n = 0;
		for (char ch : w) {
			std::size_t &slot = h.next[n][static_cast<std::size_t>(ch - 'a')];
			if (slot == 0) {
				slot = h.next.size();
				h.next.push_back({});
				h.reached.push_back(false);
			}
			n = h.next[n][static_cast<std::size_t>(ch - 'a')];
		}
		ends.push_back(n);
	}
	for (std::size_t r = 0; r < h.grid.size(); r++) {
		for (std::size_t c = 0; c < h.grid[r].size(); c++) {
			h.walk(r, c, 0);
		}
	}
	std::vector<long long> out;
	for (std::size_t i = 0; i < ends.size(); i++) {
		if (ends[i] != 0 && h.reached[ends[i]]) {
			out.push_back(static_cast<long long>(i));
		}
	}
	return out;
}
