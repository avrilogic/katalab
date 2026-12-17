#include <string>
#include <vector>

long long prime_lockers(long long n) {
	long long count = 0;
	for (long long k = 2; k < n; k++) {
		long long d = 2;
		while (d * d <= k && k % d != 0) {
			d++;
		}
		if (d * d > k) {
			count++;
		}
	}
	return count;
}
