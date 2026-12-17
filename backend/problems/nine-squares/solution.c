#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

struct puzzle {
	int64_t *g;
	unsigned rows[9], cols[9], boxes[9];
};

static void mark(struct puzzle *p, size_t r, size_t c, int64_t d, bool on) {
	unsigned bit = 1u << d;
	size_t b = r / 3 * 3 + c / 3;
	if (on) {
		p->rows[r] |= bit;
		p->cols[c] |= bit;
		p->boxes[b] |= bit;
		p->g[r * 9 + c] = d;
	} else {
		p->rows[r] &= ~bit;
		p->cols[c] &= ~bit;
		p->boxes[b] &= ~bit;
		p->g[r * 9 + c] = 0;
	}
}

static int ones(unsigned m) {
	int n = 0;
	for (; m != 0; m &= m - 1) {
		n++;
	}
	return n;
}

static bool solve(struct puzzle *p) {
	size_t br = 9, bc = 9;
	unsigned bfree = 0;
	int bcount = 10;
	for (size_t r = 0; r < 9; r++) {
		for (size_t c = 0; c < 9; c++) {
			if (p->g[r * 9 + c] != 0) {
				continue;
			}
			unsigned avail = ~(p->rows[r] | p->cols[c] | p->boxes[r / 3 * 3 + c / 3]) & 0x3FEu;
			int n = ones(avail);
			if (n < bcount) {
				br = r;
				bc = c;
				bfree = avail;
				bcount = n;
			}
		}
	}
	if (br == 9) {
		return true;
	}
	for (int64_t d = 1; d <= 9; d++) {
		if (bfree & (1u << d)) {
			mark(p, br, bc, d, true);
			if (solve(p)) {
				return true;
			}
			mark(p, br, bc, d, false);
		}
	}
	return false;
}

int64_t *fill_grid(size_t grid_rows, size_t grid_cols, int64_t grid[grid_rows][grid_cols], size_t *out_rows, size_t *out_cols) {
	struct puzzle p = {calloc(81, sizeof(int64_t)), {0}, {0}, {0}};
	if (p.g == NULL) {
		abort();
	}
	for (size_t r = 0; r < 9; r++) {
		for (size_t c = 0; c < 9; c++) {
			if (grid[r][c] != 0) {
				mark(&p, r, c, grid[r][c], true);
			}
		}
	}
	solve(&p);
	*out_rows = 9;
	*out_cols = 9;
	return p.g;
}
