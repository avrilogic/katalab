#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

int64_t power_mod(int64_t base, int64_t exponent, int64_t modulus) {
	int64_t result = 1 % modulus, b = base % modulus;
	for (int64_t e = exponent; e > 0; e >>= 1) {
		if (e & 1) {
			result = result * b % modulus;
		}
		b = b * b % modulus;
	}
	return result;
}
