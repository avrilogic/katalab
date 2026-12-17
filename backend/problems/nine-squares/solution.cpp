#include <string>
#include <vector>

#include <array>
#include <bit>

struct Puzzle {
	std::vector<std::vector<long long>> g;
	std::array<unsigned, 9> rows{}, cols{}, boxes{};

	void mark(std::size_t r, std::size_t c, long long d, bool on) {
		const unsigned bit = 1u << d;
		const std::size_t b = r / 3 * 3 + c / 3;
		for (unsigned *m : {&rows[r], &cols[c], &boxes[b]}) {
			*m = on ? *m | bit : *m & ~bit;
		}
		g[r][c] = on ? d : 0;
	}

	bool solve() {
		std::size_t br = 9, bc = 9;
		unsigned bavail = 0;
		int bcount = 10;
		for (std::size_t r = 0; r < 9; r++) {
			for (std::size_t c = 0; c < 9; c++) {
				if (g[r][c] != 0) {
					continue;
				}
				const unsigned avail = ~(rows[r] | cols[c] | boxes[r / 3 * 3 + c / 3]) & 0x3FEu;
				if (std::popcount(avail) < bcount) {
					br = r;
					bc = c;
					bavail = avail;
					bcount = std::popcount(avail);
				}
			}
		}
		if (br == 9) {
			return true;
		}
		for (long long d = 1; d <= 9; d++) {
			if (bavail & (1u << d)) {
				mark(br, bc, d, true);
				if (solve()) {
					return true;
				}
				mark(br, bc, d, false);
			}
		}
		return false;
	}
};

std::vector<std::vector<long long>> fill_grid(std::vector<std::vector<long long>> grid) {
	Puzzle p{std::vector<std::vector<long long>>(9, std::vector<long long>(9, 0))};
	for (std::size_t r = 0; r < 9; r++) {
		for (std::size_t c = 0; c < 9; c++) {
			if (grid[r][c] != 0) {
				p.mark(r, c, grid[r][c], true);
			}
		}
	}
	p.solve();
	return p.g;
}
