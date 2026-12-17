#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

/* Open addressing: a table twice as large as the parcels. */
int64_t *parcel_pair(const int64_t *weights, size_t weights_len, int64_t limit, size_t *out_len) {
	size_t size = 2 * weights_len + 1;
	int64_t *keys = malloc(size * sizeof *keys);
	size_t *places = malloc(size * sizeof *places);
	bool *used = calloc(size, sizeof *used);
	int64_t *out = malloc(2 * sizeof *out);
	if (keys == NULL || places == NULL || used == NULL || out == NULL) {
		abort();
	}
	*out_len = 0;
	for (size_t j = 0; j < weights_len && *out_len == 0; j++) {
		int64_t want = limit - weights[j];
		for (size_t h = (size_t)((uint64_t)want * 0x9E3779B97F4A7C15u % size); used[h]; h = (h + 1) % size) {
			if (keys[h] == want) {
				out[0] = (int64_t)places[h];
				out[1] = (int64_t)j;
				*out_len = 2;
				break;
			}
		}
		size_t h = (size_t)((uint64_t)weights[j] * 0x9E3779B97F4A7C15u % size);
		while (used[h] && keys[h] != weights[j]) {
			h = (h + 1) % size;
		}
		if (!used[h]) {
			used[h] = true;
			keys[h] = weights[j];
			places[h] = j;
		}
	}
	free(keys);
	free(places);
	free(used);
	return out;
}
