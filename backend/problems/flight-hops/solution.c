#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#include <string.h>

int64_t cheapest_trip(int64_t n, size_t flights_rows, size_t flights_cols, int64_t flights[flights_rows][flights_cols], int64_t origin,
                      int64_t target, int64_t stops) {
	size_t count = (size_t)n;
	int64_t *price = malloc((count + 1) * sizeof *price);
	int64_t *next = malloc((count + 1) * sizeof *next);
	if (price == NULL || next == NULL) {
		abort();
	}
	for (size_t i = 0; i < count; i++) {
		price[i] = INT64_MAX;
	}
	price[origin] = 0;
	for (int64_t round = 0; round <= stops; round++) {
		memcpy(next, price, count * sizeof *price);
		for (size_t i = 0; i < flights_rows; i++) {
			int64_t a = flights[i][0], b = flights[i][1], p = flights[i][2];
			if (price[a] != INT64_MAX && price[a] + p < next[b]) {
				next[b] = price[a] + p;
			}
		}
		memcpy(price, next, count * sizeof *price);
	}
	int64_t r = price[target] == INT64_MAX ? -1 : price[target];
	free(price);
	free(next);
	return r;
}
