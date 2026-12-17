#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t start_station(const int64_t *charge, size_t charge_len, const int64_t *drain, size_t drain_len) {
	(void)drain_len;
	int64_t total = 0, tank = 0;
	size_t start = 0;
	for (size_t i = 0; i < charge_len; i++) {
		total += charge[i] - drain[i];
		tank += charge[i] - drain[i];
		if (tank < 0) {
			start = i + 1;
			tank = 0;
		}
	}
	return total < 0 ? -1 : (int64_t)start;
}
