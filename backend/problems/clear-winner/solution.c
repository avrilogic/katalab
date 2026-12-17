#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t clear_winner(const int64_t *ballots, size_t ballots_len) {
	int64_t candidate = -1;
	size_t lead = 0;
	for (size_t i = 0; i < ballots_len; i++) {
		if (lead == 0) {
			candidate = ballots[i];
		}
		if (ballots[i] == candidate) {
			lead++;
		} else {
			lead--;
		}
	}
	size_t votes = 0;
	for (size_t i = 0; i < ballots_len; i++) {
		if (ballots[i] == candidate) {
			votes++;
		}
	}
	return 2 * votes > ballots_len ? candidate : -1;
}
