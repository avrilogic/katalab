#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

bool can_reach(size_t presets_rows, size_t presets_cols, int64_t presets[presets_rows][presets_cols], const int64_t *goal, size_t goal_len) {
	bool got[3] = {false, false, false};
	for (size_t r = 0; r < presets_rows; r++) {
		bool fits = true;
		for (size_t k = 0; k < goal_len && k < presets_cols; k++) {
			fits = fits && presets[r][k] <= goal[k];
		}
		for (size_t k = 0; fits && k < 3; k++) {
			got[k] = got[k] || presets[r][k] == goal[k];
		}
	}
	return got[0] && got[1] && got[2];
}
