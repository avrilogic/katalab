#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t clear_winner(const int64_t *ballots, size_t ballots_len) {
	for (size_t i = 0; i < ballots_len; i++) {
		size_t votes = 0;
		for (size_t j = 0; j < ballots_len; j++) {
			if (ballots[j] == ballots[i]) {
				votes++;
			}
		}
		if (2 * votes > ballots_len) {
			return ballots[i];
		}
	}
	return -1;
}
