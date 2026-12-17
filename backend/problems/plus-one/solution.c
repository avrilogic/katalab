#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t *tick(const int64_t *digits, size_t digits_len, size_t *out_len) {
	int64_t *out = malloc((digits_len + 1) * sizeof *out);
	if (out == NULL) {
		abort();
	}
	bool carry = true;
	for (size_t i = digits_len; i > 0; i--) {
		int64_t d = digits[i - 1] + (carry ? 1 : 0);
		carry = d == 10;
		out[i] = carry ? 0 : d;
	}
	out[0] = 1;
	if (carry) {
		*out_len = digits_len + 1;
		return out;
	}
	for (size_t i = 0; i < digits_len; i++) {
		out[i] = out[i + 1];
	}
	*out_len = digits_len;
	return out;
}
