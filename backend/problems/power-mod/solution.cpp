#include <string>
#include <vector>

long long power_mod(long long base, long long exponent, long long modulus) {
	long long result = 1 % modulus, b = base % modulus;
	for (long long e = exponent; e > 0; e >>= 1) {
		if (e & 1) {
			result = result * b % modulus;
		}
		b = b * b % modulus;
	}
	return result;
}
